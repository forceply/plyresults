import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import * as node from "../pkg/node.js";
import * as web from "../pkg/web.js";
web.initSync(readFileSync(new URL("../pkg/plyresults_bg.wasm", import.meta.url)));
const root=fileURLToPath(new URL("../",import.meta.url));
const fixture=path.join(root,"fixtures/room/partial-conflicts.json");
const bytes=readFileSync(fixture);
execFileSync("cargo",["build","--locked","--features","room-json","--example","partial_room_oracle"],{cwd:root,stdio:"inherit"});
const target=path.resolve(root,process.env.CARGO_TARGET_DIR??"target");
const oracle=path.join(target,"debug","examples",process.platform==="win32"?"partial_room_oracle.exe":"partial_room_oracle");
for (const scope of ["room","resolved_round"]) {
  const n=node.parsePartialChessComRoom(bytes,undefined,scope);
  const w=web.parsePartialChessComRoom(bytes,undefined,scope);
  assert.deepEqual(n,w);
  assert.deepEqual(n,JSON.parse(execFileSync(oracle,[fixture,scope],{encoding:"utf8"})));
  assert.equal(n.observed.games.length,3);
  assert.equal(n.accepted_occurrences+n.quarantined.length,3);
  assert.equal(n.game_identity_scope,scope);
  assert.equal(n.tables.derivation.authoritative,false);
  if(scope==="room") {
    assert.deepEqual(n.quarantined,[{occurrence_index:0,reason:"conflicting_duplicate_game"},{occurrence_index:1,reason:"conflicting_duplicate_game"}]);
    assert.equal(n.accepted_occurrences,1);
    assert.equal(n.tables.derivation.complete_scope,false);
    assert.ok(n.tables.standings.rows.every(r=>r.rank===null));
  } else {
    assert.equal(n.accepted_occurrences,3);
    assert.deepEqual(n.quarantined,[]);
    assert.equal(n.tables.standings.rows.find(r=>r.name==="a").game_points,"1½");
  }
}
assert.throws(()=>node.parsePartialChessComRoom(bytes,{max_games:1}), e=>e.code==="resource_limit");
assert.throws(()=>web.parsePartialChessComRoom(bytes,undefined,"unknown"),e=>e.detail==="invalid_game_identity_scope");
const unsafe=new TextEncoder().encode('{"players":[{"username":"a","rating":9007199254740992}]}');
assert.throws(()=>node.parsePartialChessComRoom(unsafe),e=>e.detail==="snapshot_numeric_range");
console.log("Partial room native, Node and web entrypoints: exact parity, conservation, independent scope, limits, and JS integer guard PASS");
