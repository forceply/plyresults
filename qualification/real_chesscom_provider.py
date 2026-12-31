#!/usr/bin/env python3
"""Private, file-only real-room check. No networking or raw-data output.
Supply only files whose acquisition/use is authorized; report aggregate facts,
source hashes, and shape/count checks, not player IDs, names, or payloads.
"""
import argparse, collections, hashlib, json, pathlib, subprocess, sys
from fractions import Fraction

MAX_BYTES=8*1024*1024
def value(d,k): return d.get(k,{}).get("value")
def points(raw):
    if raw is None: return None
    return Fraction(raw.replace("½",".5")) if raw!="½" else Fraction(1,2)
def score(g):
    if str(g.get("status") or "").lower() in {"live","ongoing","unplayed","scheduled","cancelled","postponed","withdrawn"}:return None
    return {"1-0":(1,0),"0-1":(0,1),"1/2-1/2":(Fraction(1,2),Fraction(1,2)),"1/2-0":(Fraction(1,2),0),"0-1/2":(0,Fraction(1,2)),"0-0":(0,0),"1-0f":(1,0),"0-1f":(0,1)}.get(g.get("result"))
def inspect(path,cli,partial,entry):
    data=path.read_bytes()
    assert len(data)<=MAX_BYTES
    sha=hashlib.sha256(data).hexdigest()
    if entry:
        assert sha==entry["sha256"] and len(data)==entry["bytes"]
    raw=json.loads(data)
    def call(op,ctx=None):
        cmd=[str(cli),op,str(path)]
        if ctx is not None:cmd.append(json.dumps(ctx))
        result=json.loads(subprocess.check_output(cmd,stderr=subprocess.DEVNULL))
        assert result["ok"],"native parser rejected input"
        return result["value"]
    t=call("room_tables")
    c=call("canonical_room",{"include_observations":True})
    po=json.loads(subprocess.check_output([str(partial),str(path)],stderr=subprocess.DEVNULL))
    assert po["accepted_occurrences"]+len(po["quarantined"])==len(raw["games"])
    assert len(po["quarantined"])==0 and len(po["coalesced_occurrences"])==0
    views={x["view"]["kind"]:x["view"] for x in c["views"]}
    assert all(x["source"]["support"]=="experimental" and x["source"]["authority"]=="derived_provisional" for x in c["views"])
    assert not t["derivation"]["authoritative"]
    assert len(views["starting_list"]["rows"])==len(t["standings"]["rows"])
    assert len(views["schedule"]["rounds"])==len(raw["rounds"])
    pairings=views["pairings"]["rounds"]
    games=[g for r in pairings for g in r["games"]]+[g for r in pairings for m in r["matches"] for g in m["games"]]
    assert len(games)==len(raw["games"])
    assert len(c["observed_games"])==len(raw["games"])
    for raw_game, observed_game in zip(raw["games"], c["observed_games"]):
        # The official organizer's exports independently confirmed a
        # decisive default and both non-played draws. Only evaluate the
        # explicit lifecycle/termination records here, not generic ranking.
        if str(raw_game.get("termination") or "").casefold() == "unplayed" and not raw_game.get("status"):
            expected_status = {"1-0":"forfeit", "0-1":"forfeit", "1/2-1/2":"awarded", "0-0":"forfeit", "*":"unplayed"}.get(raw_game.get("result"))
            if expected_status:
                assert observed_game["game"]["status"] == expected_status, "non-played score status mismatch"
    assert all(r.get("title") is None or r["title"].strip() for r in t["standings"]["rows"]), "empty title leaked"
    statuses=collections.Counter(g["status"] for g in games)
    team=t["standings"]["kind"]=="team"
    match_count=sum(len(r["matches"]) for r in pairings)
    if team:
        expected=collections.defaultdict(Fraction)
        expected_groups=collections.Counter()
        for g in raw["games"]:
            sc=score(g)
            teams=(g["whiteTeam"],g["blackTeam"])
            expected_groups[(g["roundId"],*sorted(teams))]+=1
            if sc:
                for name,p in zip(teams,sc):expected[name]+=p
        actual={r["name"]:points(r["game_points"]) for r in t["standings"]["rows"]}
        assert expected==actual, "team point sum mismatch"
        assert len(expected_groups)==match_count, "team grouping mismatch"
        assert all(r["match_points"] is None and r["rank"] is None for r in t["standings"]["rows"]), "unattested match completion"
        assert all(m["first_match_points"]["state"]!="value" and m["second_match_points"]["state"]!="value" for r in pairings for m in r["matches"] if "first_match_points" in m and "second_match_points" in m)
    else:
        expected=collections.defaultdict(Fraction)
        for g in raw["games"]:
            sc=score(g)
            for side,i in (("white",0),("black",1)):
                p=g.get(side) or {}
                name=(p.get("name") or "").casefold()
                label=((g.get("metadata") or {}).get("source"+side.title()+"Name") or "").casefold()
                if not p.get("fideId") and not p.get("username") and (name=="bye" or label=="bye"):continue
                pid=p.get("id") or g.get(side+"Id")
                if pid is not None:
                    expected[str(pid)]+=0 if sc is None else sc[i]
        # Use roster IDs to prove stable identity conservation; scores on
        # supported standings are independently matched by source player ID.
        roster={value(r["participant"],"provider_id") for r in views["starting_list"]["rows"]}
        assert roster==set(expected), "player identity conservation mismatch"
        if "standings" in views:
            observed={value(r["participant"],"provider_id"):points(value(r,"game_points")["raw"]) for r in views["standings"]["rows"]}
            assert observed==expected,"individual points mismatch"
        else:
            assert all(r["rank"] is None for r in t["standings"]["rows"]),"non-ranking placements invented"
            assert sum(points(r["game_points"]) or 0 for r in t["standings"]["rows"])==sum(expected.values()),"unranked point total mismatch"
    result={"sha256":sha,"bytes":len(data),"kind":t["standings"]["kind"],"rows":len(t["standings"]["rows"]),
        "rounds":len(raw["rounds"]),"observations":len(games),"matches":match_count,"statuses":dict(sorted(statuses.items())),
        "ranked_rows":sum(r["rank"] is not None for r in t["standings"]["rows"]),"scored_match_rows":sum(r["match_points"] is not None for r in t["standings"]["rows"]),
        "independent_points_match":True,"identity_or_group_conservation":True,"quarantined":len(po["quarantined"])}
    if entry:
        for key,expected in entry["expected"].items(): assert result[key]==expected,"aggregate contract mismatch: "+key
    return result
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--file",action="append",type=pathlib.Path,required=True)
    p.add_argument("--native",required=True,type=pathlib.Path)
    p.add_argument("--partial",required=True,type=pathlib.Path)
    p.add_argument("--manifest",type=pathlib.Path)
    args=p.parse_args()
    expected={}
    if args.manifest:
        expected={x["sha256"]:x for x in json.loads(args.manifest.read_text())["captures"]}
    results=[]
    for i,path in enumerate(args.file):
        try:
            assert path.is_file() and path.stat().st_size<=MAX_BYTES,"file exceeds configured input limit"
            sha=hashlib.sha256(path.read_bytes()).hexdigest()
            if expected: assert sha in expected,"unadmitted capture hash"
            results.append(inspect(path,args.native,args.partial,expected.get(sha)))
        except Exception as error:
            # Never emit raw paths, IDs, names or provider output.
            print(json.dumps({"capture_index":i,"ok":False,"error_class":type(error).__name__,"assertion":str(error) if isinstance(error,AssertionError) else "private diagnostic withheld"}))
            return 1
    print(json.dumps({"schema_version":1,"captures":results,"all_passed":True,"transport_tested":False},indent=2))
    return 0
if __name__=="__main__":sys.exit(main())
