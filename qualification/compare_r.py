#!/usr/bin/env python3
"""Compare overlap only; no inferred board/rank and no personal row output."""
import json,sys
from collections import Counter
from pathlib import Path
from real_provider import text,number,result
root=Path(sys.argv[1]); raw=json.loads((root/"r-private.json").read_text())
rd=int(sys.argv[2])
ref=lambda op:json.loads((root/f"normalized-{op}.json").read_text())
def compare(actual,expected,fields):
    misses=Counter(field for a,b in zip(actual,expected) for field,x,y in zip(fields,a,b) if x!=y)
    return {"rows":len(actual),"expected_rows":len(expected),"fields":len(fields)*min(len(actual),len(expected)),
            "mismatches_by_field":dict(misses),"row_count_match":len(actual)==len(expected),"exact":actual==expected}
starting=ref("starting_list"); closing=ref("standings"); pairs=ref("individual_pairings")
a=[[text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["fide_id"])] for r in raw["starting"]]
b=[r[1:] for r in starting]
c=[[number(r["starting_rank"]),text(r["name"]),text(r["federation"]),number(r["rating"]),number(r["points"])] for r in raw["closing"]]
d=[r[1:] for r in closing]
rr=raw["rounds"][rd-1] if isinstance(raw["rounds"],list) else list(raw["rounds"].values())[rd-1]
def scores(white,black):
    white=number(white);black=number(black)
    if white is None and black is None:return None
    if white is None or black is None: return f"{white or '?'}-{black or '?'}"
    return f"{white}-{black}"
required={"white_rank","white","black_rank","black","white_result","black_result"}
if not rr or not required.issubset(rr[0]):
    raise SystemExit("R pairings output schema changed; no comparison admitted")
q=[]
for r in rr:
    bn=number(r["black_rank"]);bname=text(r["black"])
    if bn is None and bname and bname.casefold()=="not paired": bname=None
    q.append([number(r["white_rank"]),text(r["white"]),bn,bname,scores(r["white_result"],r["black_result"])])
rpair=[[r[1],r[2],r[3],r[4],r[5]] for r in pairs]
report={"package_version":raw["package_version"],"retrieval_and_parse_seconds":raw["elapsed_seconds"],
        "dependency_versions":raw["dependency_versions"],"dependency_closure":raw.get("dependency_closure"),
        "starting":compare(a,b,["name","federation","rating","fide_id"]),
        "closing":compare(c,d,["starting_rank","name","federation","rating","points"]),
        "pairings":compare(q,rpair,["white_start_no","white_name","black_start_no","black_name","result"]),
        "unexposed_fields":["starting_list.start_no","standings.rank","individual_pairings.board"],
        "executed":True}
report["comparison_exact"]=all(report[k]["exact"] for k in ("starting","closing","pairings"))
# A comparator disagreement is useful evidence, not a native parser failure.
# The independent HTML/XLSX gate must still pass separately; explicitly
# report nonexact comparator rather than silently skipping/discarding it.
Path(sys.argv[3]).write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps(report,indent=2))
