#!/usr/bin/env python3
"""Seven randomized paired rounds with exact logical/decoded output checks."""
import argparse,hashlib,json,random,statistics,subprocess,time
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("--native",type=Path,required=True);p.add_argument("--corpus",type=Path,required=True);p.add_argument("--node",type=Path,required=True);p.add_argument("--report",type=Path,required=True)
a=p.parse_args()
rng=random.Random(20261228)
report={"schema":1,"release":"0.1.0","measurements":[]}
for x in json.loads((a.corpus/"manifest.json").read_text()):
 f=a.corpus/x["name"]; assert hashlib.sha256(f.read_bytes()).hexdigest()==x["sha256"]
 expected=json.loads(f.with_suffix(".expected.json").read_text())
 # Full operation output, not only counts; native JSON projection is included
 # in its timing, Node output object construction in its timing.
 cmds={"native-semantic":[str(a.native),"standings",str(f),"3"],
       "native-decode":[str(a.native),"decode",str(f),"3"],
       "calamine-decode":[str(a.native),"calamine",str(f),"3"],
       "wasm-semantic":["node",str(a.node),"standings",str(f),"3"],
       "wasm-decode":["node",str(a.node),"decode",str(f),"3"],
       "exceljs-decode":["node",str(a.node),"exceljs",str(f),"3"]}
 raw={k:[] for k in cmds}; sem=None
 for rnd in range(7):
  order=list(cmds);rng.shuffle(order)
  for key in order:
   start=time.perf_counter_ns()
   v=json.loads(subprocess.check_output(cmds[key],stderr=subprocess.DEVNULL))
   wall=time.perf_counter_ns()-start
   payload=v.pop("value")
   if key.endswith("-decode"):
    assert payload==expected,(key,x["name"],"decoded grid mismatch")
   else:
    assert len(payload["rows"])==x["rows"]
    if sem is None: sem=payload
    assert payload==sem,(key,x["name"],"semantic mismatch")
   v["process_setup_and_run_ns"]=wall
   v["round"]=rnd
   v["output_sha256"]=hashlib.sha256(json.dumps(payload,sort_keys=True,separators=(",",":")).encode()).hexdigest()
   raw[key].append(v)
 summary={}
 for key,items in raw.items():
  warm=[n for row in items for n in row["timings_ns"]]; warm.sort()
  summary[key]={"median_ms":statistics.median(warm)/1e6,"p95_ms":warm[(95*len(warm)+99)//100-1]/1e6,
                "process_setup_and_run_median_ms":statistics.median([v["process_setup_and_run_ns"] for v in items])/1e6}
  if "allocation_calls_and_requested_bytes" in items[0]:
   alloc=[v for item in items for v in item["allocation_calls_and_requested_bytes"]]
   summary[key]["allocation_calls_median"]=statistics.median(x[0] for x in alloc)
   summary[key]["allocation_requested_bytes_median"]=statistics.median(x[1] for x in alloc)
  rss=[v.get("peak_rss_kib",v.get("rss_bytes",0)/1024) for v in items]
  summary[key]["peak_rss_kib"]=max(v for v in rss if v is not None)
 report["measurements"].append({"corpus":x,"summary":summary,"raw":raw})
a.report.write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps([{"corpus":v["corpus"],"summary":v["summary"]} for v in report["measurements"]],indent=2))
