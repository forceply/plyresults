#!/usr/bin/env python3
"""Compare overlapping fields from independently produced HTML reference rows."""
import json,sys
from pathlib import Path
from real_provider import text,number,result
root=Path(sys.argv[1]); raw=json.loads((root/"r-private.json").read_text())
rd=int(sys.argv[2])
ref=lambda op:json.loads((root/f"normalized-{op}.json").read_text())
starting=ref("starting_list")
closing=ref("standings")
pairs=ref("individual_pairings")
# Starting rank API omits explicit start number; do not infer it from row order.
a=[[text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["fide_id"])] for r in raw["starting"]]
b=[r[1:] for r in starting]
c=[[number(r["starting_rank"]),text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["points"])] for r in raw["closing"]]
d=[r[1:] for r in closing]
# Inspect schema only, never values, when undocumented round field names differ.
rr=raw["rounds"][rd-1] if isinstance(raw["rounds"],list) else list(raw["rounds"].values())[rd-1]
keys=set(rr[0]) if rr else set()
def key(*names):
    found=[k for k in names if k in keys]
    if len(found)!=1: raise ValueError("unadmitted pairings schema")
    return found[0]
try:
    board=key("board","board_number","bo")
    white=key("white","white_name","name_white","white_player")
    black=key("black","black_name","name_black","black_player")
    res=key("result","game_result")
    q=[[number(r[board]),text(r[white]),text(r[black]),result(r[res])] for r in rr]
    rpair=[[r[0],r[2],r[4],r[5]] for r in pairs]
    pair_status={"status":"pass" if q==rpair else "mismatch","rows":len(q),"fields":4*len(q)}
except ValueError:
    pair_status={"status":"unadmitted_schema","column_names":sorted(keys),"rows":len(rr)}
report={"package_version":raw["package_version"],"retrieval_and_parse_seconds":raw["elapsed_seconds"],
        "dependency_versions":raw["dependency_versions"],
        "starting":{"rows":len(a),"fields":4*len(a),"exact":a==b},
        "closing":{"rows":len(c),"fields":5*len(c),"exact":c==d},
        "pairings":pair_status}
report["passed"]=a==b and c==d and pair_status["status"]=="pass"
Path(sys.argv[3]).write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report,indent=2))
if not report["passed"]: raise SystemExit(1)
