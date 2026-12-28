#!/usr/bin/env python3
"""Local/ephemeral official provider parity; public output is aggregate only."""
import argparse, hashlib, json, re, statistics, subprocess, time, unicodedata
from pathlib import Path
from urllib.request import Request, urlopen
from bs4 import BeautifulSoup
from chess_results.parse import parse_pairings, parse_starting_rank

def text(x):
    if x is None: return None
    s=unicodedata.normalize("NFC", " ".join(str(x).split()))
    return s or None

def number(x):
    s=text(x)
    if s is None: return None
    s=s.replace(",", ".").replace("½", ".5")
    if re.fullmatch(r"\d+\.0+",s): s=s.split(".")[0]
    if s.startswith("."): s="0"+s
    return s

def result(x):
    s=text(x)
    return None if s is None else s.replace(" ","").replace("½","0.5").replace(",",".").replace("–","-").replace("—","-")

def digest(rows):
    return hashlib.sha256(json.dumps(rows,ensure_ascii=False,separators=(",",":"),sort_keys=True).encode()).hexdigest()

def table(html,op):
    expected={"starting_list":("No.","Name"),"standings":("Rk.","Name"),"individual_pairings":("Bo.","White")}[op]
    doc=BeautifulSoup(html,"html.parser")
    matches=[]
    for t in doc.select("table.CRs1"):
        rows=[[c.get_text(" ",strip=True) for c in tr.find_all(["td","th"],recursive=False)] for tr in t.find_all("tr")]
        if rows and all(x in rows[0] for x in expected): matches.append(rows)
    if len(matches)!=1: raise ValueError("official HTML table shape unavailable or ambiguous")
    return matches[0]

def html_rows(raw,op):
    h,*rs=table(raw,op); out=[]
    idx=lambda key:h.index(key)
    for r in rs:
        if len(r)!=len(h): continue
        get=lambda k:r[idx(k)]
        if not re.fullmatch(r"\d+",r[0].strip()): continue
        if op=="starting_list":
            out.append([number(get("No.")),text(get("Name")),text(get("FED")),number(get("Rtg")),number(get("FideID"))])
        elif op=="standings":
            out.append([number(get("Rk.")),number(get("SNo")),text(get("Name")),text(get("FED")),number(get("Rtg")),number(get("Pts."))])
        else:
            black_no=number(r[len(h)-1-h[::-1].index("No.")])
            black_name=text(get("Black"))
            # The explicit English provider placeholder is not a player.
            if black_no is None and black_name and black_name.casefold()=="not paired":
                black_name=None
            out.append([number(get("Bo.")),number(r[h.index("No.")]),text(get("White")),black_no,black_name,result(get("Result"))])
    if not out: raise ValueError("empty official table")
    return out

def native_rows(v,op,rd):
    if op=="starting_list": return [[number(r["start_no"]),text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["fide_id"])] for r in v["rows"]]
    if op=="standings": return [[number(r["rank"]),number(r["start_no"]),text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["game_points"])] for r in v["rows"]]
    rows=[r for group in v["rounds"] if group["round"] is None or number(group["round"])==str(rd) for r in group["rows"]]
    return [[number(r["board"]),number(r["white_start_no"]),text(r["white_name"]),number(r["black_start_no"]),text(r["black_name"]),result(r["result"])] for r in rows]

def py_rows(raw,op,rd):
    if op=="starting_list": return [[number(p.start_no),text(p.name),text(p.federation),number(p.rating),number(p.fide_id)] for p in parse_starting_rank(raw)]
    if op=="individual_pairings":
        # The comparator exposes the exact printed marker separately.
        def printed(ref):
            return text(ref.name + (" " + ref.marker if ref.marker else "")) if ref else None
        return [[number(p.board),number(p.white.start_no),printed(p.white),number(p.black.start_no) if p.black else None,printed(p.black),result(p.raw_result)] for p in parse_pairings(raw,rd)]
    return None

def stats(vals):
    ordered=sorted(vals)
    return {"median_ms":statistics.median(vals)/1e6,"p95_ms":ordered[(len(vals)*95+99)//100-1]/1e6,"observations_ns":vals}

def fetch(url):
    req=Request(url,headers={"User-Agent":"PlyResults qualification (read-only; https://github.com/forceply/plyresults)"})
    t=time.perf_counter_ns()
    with urlopen(req,timeout=30) as f:
        # Provider redirects must stay on HTTPS official Chess-results host.
        from urllib.parse import urlparse
        host=urlparse(f.url)
        if host.scheme!="https" or not re.fullmatch(r"(?:s[0-9]{1,3}\.)?chess-results\.com",host.hostname or ""):
            raise ValueError("unexpected redirect")
        body=f.read(16*1024*1024+1)
        if len(body)>16*1024*1024: raise ValueError("provider response exceeds 16 MiB")
    return body,time.perf_counter_ns()-t

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--native",type=Path,required=True)
    p.add_argument("--id",required=True)
    p.add_argument("--round",type=int,required=True)
    p.add_argument("--scratch",type=Path,required=True)
    p.add_argument("--report",type=Path,required=True)
    p.add_argument("--manifest",type=Path)
    p.add_argument("--capture-local",action="store_true",help="write new raw-local manifest candidate, never auto-admit")
    p.add_argument("--existing",action="store_true",help="use already-captured files, no network")
    a=p.parse_args()
    if not re.fullmatch(r"[0-9]{1,12}",a.id) or not 1<=a.round<=100: raise SystemExit("invalid tournament/round")
    a.scratch.mkdir(mode=0o700,parents=True,exist_ok=True)
    expected=json.loads(a.manifest.read_text()) if a.manifest else None
    if expected and (expected["tournament"]!=a.id or expected["round"]!=a.round): raise SystemExit("manifest tournament/round mismatch")
    if not expected and not a.capture_local: raise SystemExit("fixed expectation manifest required")
    report={"schema":1,"tournament":a.id,"round":a.round,"cases":[]}
    candidate={"schema":1,"tournament":a.id,"round":a.round,"cases":{}}
    failure=False
    for art,op in [(0,"starting_list"),(1,"standings"),(2,"individual_pairings")]:
        html=a.scratch/f"view-{art}.html"; sheet=a.scratch/f"view-{art}.xlsx"
        retrieval={}
        if not a.existing:
            url=f"https://s2.chess-results.com/tnr{a.id}.aspx?lan=1&art={art}&rd={a.round}&zeilen=0&turdet=NO&flag=NO"
            for kind,dest,u in [("html",html,url),("xlsx",sheet,url+"&prt=4&excel=2010")]:
                body,ns=fetch(u); dest.write_bytes(body); retrieval[kind]=ns; time.sleep(2)
        raw=html.read_text(encoding="utf-8",errors="strict")
        h=html_rows(raw,op)
        raw_hash={"html":hashlib.sha256(html.read_bytes()).hexdigest(),"xlsx":hashlib.sha256(sheet.read_bytes()).hexdigest()}
        rowhash=digest(h)
        snap={"raw_sha256":raw_hash,"expected_normalized_sha256":rowhash,"rows":len(h)}
        candidate["cases"][op]=snap
        # Official HTML change is upstream drift; never promote new evidence automatically.
        prior=expected["cases"][op] if expected else None
        if prior and (prior["expected_normalized_sha256"]!=rowhash or prior["rows"]!=len(h)):
            report["cases"].append({"op":op,"status":"upstream_semantics_changed","rows":len(h),"raw_sha256":raw_hash})
            failure=True; continue
        n=json.loads(subprocess.check_output([str(a.native),op,str(sheet),"8"],stderr=subprocess.DEVNULL))
        rows=native_rows(n["value"],op,a.round)
        same=rows==h
        if not same: failure=True
        digest_match=digest(rows)==rowhash
        nstats=stats(n["timings_ns"])
        py=py_rows(raw,op,a.round)
        comp=None
        if py is not None:
            vals=[]
            for _ in range(8):
                t=time.perf_counter_ns(); p_rows=py_rows(raw,op,a.round); vals.append(time.perf_counter_ns()-t)
                assert p_rows==py
            comp={"rows":len(py),"exact":py==h,"timing":stats(vals)}
            if py!=h: failure=True
        case={"op":op,"status":"pass" if same else "parser_mismatch","rows":len(h),"fields":sum(map(len,h)),
              "expected_sha256":rowhash,"native_sha256":digest(rows),"digest_match":digest_match,
              "raw_sha256":raw_hash,"raw_byte_drift":prior is not None and prior["raw_sha256"]!=raw_hash,
              "retrieval_ns":retrieval,"native_xlsx_parse":nstats,"python_html_parse":comp}
        # Raw normalized data is private, used by separately executed R adapter only.
        (a.scratch/f"normalized-{op}.json").write_text(json.dumps(h,ensure_ascii=False))
        report["cases"].append(case)
    if a.capture_local:
        (a.scratch/"manifest-candidate.json").write_text(json.dumps(candidate,indent=2)+"\n")
    report["passed"]=not failure
    a.report.write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps({"passed":report["passed"],"cases":[{k:v for k,v in c.items() if k in ("op","status","rows","fields","raw_byte_drift","digest_match")} for c in report["cases"]]}))
    if failure: raise SystemExit(1)

if __name__=="__main__": main()
