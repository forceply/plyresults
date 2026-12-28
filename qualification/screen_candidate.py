#!/usr/bin/env python3
"""Screen paired p95/RSS guardrails; a repeat must resolve every repeated miss."""
import json,sys
from pathlib import Path
def misses(path):
  rows=json.loads(Path(path).read_text());out={}
  for r in rows:
    b,c=r["summary"]["baseline"],r["summary"]["candidate"]
    rss="peak_rss_kib" if "peak_rss_kib" in b else "rss_mib"
    ratios={"p95":c["p95_ms"]/b["p95_ms"],"rss":c[rss]/b[rss]}
    for k,cap in (("p95",1.05),("rss",1.10)):
      if ratios[k]>cap:out[f'{r["case"]}:{k}']=ratios[k]
  return out
first=misses(sys.argv[1])
second=misses(sys.argv[2]) if len(sys.argv)>2 else first
persistent={k:{"first":first[k],"second":second[k]} for k in first.keys()&second.keys()}
# Also reject a novel miss on repeat: no untested exception silently waived.
novel={k:second[k] for k in second.keys()-first.keys()}
print(json.dumps({"first_misses":first,"repeat_misses":second,"persistent":persistent,"novel":novel}))
if persistent or novel:raise SystemExit(1)
