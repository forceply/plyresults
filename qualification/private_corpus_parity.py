#!/usr/bin/env python3
"""Replay only owner-admitted local corpus; never output source IDs or rows."""
import argparse,hashlib,json,subprocess
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("--source",type=Path,required=True)
p.add_argument("--baseline",required=True)
p.add_argument("--candidate",required=True)
p.add_argument("--aggregate",type=Path,required=True)
a=p.parse_args()
manifest=a.source/"capture_index.json"
cases=json.loads(manifest.read_text())
counts={}
for v in cases:
 ident=v["id"]
 if Path(ident).name!=ident or ident in (".",".."): raise SystemExit("invalid fixture identifier")
 x=a.source/(ident+".xlsx");h=a.source/(ident+".html")
 assert hashlib.sha256(x.read_bytes()).hexdigest()==v["xlsx_sha256"],"xlsx source changed"
 assert hashlib.sha256(h.read_bytes()).hexdigest()==v["html_sha256"],"html source changed"
 base=json.loads(subprocess.check_output([a.baseline,"auto",str(x)],stderr=subprocess.DEVNULL))
 cand=json.loads(subprocess.check_output([a.candidate,"auto",str(x)],stderr=subprocess.DEVNULL))
 assert base==cand and base["ok"],"full DTO mismatch"
 kind=base["value"]["table_kind"];counts[kind]=counts.get(kind,0)+1
report={"verified_captures":len(cases),"full_dto_matches":len(cases),"shapes":counts}
a.aggregate.write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report))
