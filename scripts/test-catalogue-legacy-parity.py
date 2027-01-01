#!/usr/bin/env python3
"""Compare only public existing 0.3.0 API fixture outputs with an exact candidate."""
import collections
import hashlib
import json
import pathlib
import subprocess
import sys
root = pathlib.Path(__file__).resolve().parent.parent
old, new = (pathlib.Path(a).resolve() for a in sys.argv[1:3])
cases = collections.Counter()
successes = collections.Counter()
errors = collections.Counter()
aggregate = hashlib.sha256()
def check(category, binary, args):
    replies = [subprocess.run([str(directory / binary), *args], check=False, capture_output=True, timeout=30) for directory in (old, new)]
    a, b = replies
    if (a.returncode, a.stdout, a.stderr) != (b.returncode, b.stdout, b.stderr):
        raise AssertionError((category, [pathlib.Path(x).name for x in args], a.returncode, b.returncode, hashlib.sha256(a.stdout).hexdigest(), hashlib.sha256(b.stdout).hexdigest()))
    cases[category] += 1
    ok = a.returncode == 0
    if ok:
        projected = json.loads(a.stdout)
        if isinstance(projected, dict) and "ok" in projected:
            ok = projected["ok"]
    (successes if ok else errors)[category] += 1
    for arg in [category, binary, *[pathlib.Path(x).name for x in args]]:
        aggregate.update(arg.encode() + b"\0")
    aggregate.update(a.stdout + b"\0" + a.stderr + b"\0" + str(a.returncode).encode())
for f in sorted((root / "fixtures/admitted").glob("*.xlsx")):
    check("xlsx_auto", "native_oracle_cli", ["auto", str(f)])
    check("xlsx_canonical", "native_oracle_cli", ["canonical", str(f), "auto", "{}"])
for f in sorted((root / "fixtures/room").glob("*.json")):
    if f.name == "manifest.json":
        continue
    check("room_full", "native_oracle_cli", ["room_tables", str(f)])
    check("room_canonical", "native_oracle_cli", ["canonical_room", str(f), '{"include_observations":true}'])
    check("room_partial", "partial_room_oracle", [str(f), "room"])
    check("room_partial_round_scope", "partial_room_oracle", [str(f), "resolved_round"])
for op in ("provider_support", "room_capabilities", "default_limits"):
    check(op, "native_oracle_cli", [op])
for provider, clock in (("chess_com", "180+2"), ("chess_com", "40/5400:1800+30"), ("chess_results", "90 Minuten + 30 Sekunden"), ("lichess", "180")):
    check("clock", "native_oracle_cli", ["normalize_time_control", provider, json.dumps(clock)])
print(json.dumps({"exact_output_and_error_bytes":True,"cases":dict(cases),"successes":dict(successes),"errors":dict(errors),"total":sum(cases.values()),"aggregate_sha256":aggregate.hexdigest(),"private_data":False},sort_keys=True))
