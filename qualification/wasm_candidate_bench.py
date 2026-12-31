#!/usr/bin/env python3
"""Same package-level Node/WASM workloads, steady warm and startup separately."""
import argparse,hashlib,json,os,random,statistics,subprocess
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("--candidate-module",type=Path,required=True)
p.add_argument("--baseline-module",type=Path,help="Exact separately installed current registry package; default historical baseline")
p.add_argument("--calibrate-aa",action="store_true",help="Independent second baseline process per paired block")
p.add_argument("--node",type=Path,required=True)
p.add_argument("--corpus",type=Path,required=True)
p.add_argument("--report",type=Path,required=True)
a=p.parse_args()
rng=random.Random(2361);report=[]
for n in (41,500,5000):
 for op in ("decode","standings"):
  f=a.corpus/f"standings-{n}.xlsx"
  raw={"baseline":[],"candidate":[]}
  if a.calibrate_aa:raw["baseline_aa"]=[]
  if op=="decode":raw["exceljs"]=[]
  expected=None
  for rnd in range(7):
   order=list(raw);rng.shuffle(order)
   for key in order:
    env=os.environ.copy();env["PLYRESULTS_QUAL_WARMUPS"]="12"
    if key=="candidate":env["PLYRESULTS_QUAL_MODULE"]=a.candidate_module.resolve().as_uri()
    elif key in ("baseline","baseline_aa") and a.baseline_module:env["PLYRESULTS_QUAL_MODULE"]=a.baseline_module.resolve().as_uri()
    data=json.loads(subprocess.check_output(["node",str(a.node),"exceljs" if key=="exceljs" else op,str(f),"15"],env=env,stderr=subprocess.DEVNULL))
    out=data.pop("value")
    if expected is None:expected=out
    assert out==expected,(n,op,key,"exact output mismatch")
    data["round"]=rnd;raw[key].append(data)
  summary={}
  for key,items in raw.items():
   vals=sorted(v for i in items for v in i["timings_ns"])
   summary[key]={"median_ms":statistics.median(vals)/1e6,"p95_ms":vals[(95*len(vals)+99)//100-1]/1e6,"init_median_ms":statistics.median(i["init_ms"] for i in items),"rss_mib":max(i["rss_bytes"] for i in items)/1048576}
  report.append({"case":f"{n}rows-{op}","rows":n,"op":op,"warmups":12,"iterations":15,"sha256":hashlib.sha256(f.read_bytes()).hexdigest(),"output_sha256":hashlib.sha256(json.dumps(expected,sort_keys=True,separators=(",",":")).encode()).hexdigest(),"summary":summary,"raw":raw})
  print(n,op,summary,flush=True)
a.report.write_text(json.dumps(report,indent=2)+"\n")
