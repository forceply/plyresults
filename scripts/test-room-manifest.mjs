import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdtempSync,rmSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';
import * as node from '../pkg/node.js';
import * as web from '../pkg/web.js';
import {generateRoomScaleFixtures} from './generate-room-scale-fixtures.mjs';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const target=process.env.CARGO_TARGET_DIR?path.resolve(root,process.env.CARGO_TARGET_DIR):path.join(root,'target');
const bin=path.join(target,'debug','examples',process.platform==='win32'?'native_oracle_cli.exe':'native_oracle_cli');
web.initSync(readFileSync(path.join(root,'pkg/plyresults_bg.wasm')));
const manifest=JSON.parse(readFileSync(path.join(root,'fixtures/room/manifest.json')));
const ctx={include_observations:true};
const capture=fn=>{try{return{ok:true,value:fn()}}catch(e){return{ok:false,error:e.toJSON()}}};
function check(file,bytes,expected){
 const raw=JSON.parse(execFileSync(bin,['canonical_room',file,JSON.stringify(ctx)],{encoding:'utf8',maxBuffer:48*1024*1024}));
 for(const api of [node,web])assert.deepStrictEqual(capture(()=>api.parseExperimentalChessComRoom(bytes,ctx)),raw,file);
 assert.equal(raw.ok,expected.expect_ok??true,file);
 if(!raw.ok){assert.equal(raw.error.detail,expected.expected_error_detail);return;}
 const v=raw.value;
 assert.equal(v.derivation.authoritative,false);
 const kinds=Object.fromEntries(v.views.map(x=>[x.view.kind,x]));
 assert.equal(kinds.starting_list.view.rows.length,expected.expected_rows??expected.rows);
 assert.equal(kinds.schedule.view.rounds.length,expected.expected_rounds??expected.rounds);
 const rounds=kinds.pairings.view.rounds;
 const games=rounds.flatMap(r=>[...r.games,...r.matches.flatMap(m=>m.games)]);
 const matches=rounds.flatMap(r=>r.matches);
 assert.equal(matches.length,expected.expected_matches??expected.matches);
 if(expected.games!==undefined)assert.equal(games.length,expected.games);
 else {
  if(expected.expected_kind==='player')assert.equal(games.length,expected.expected_games);
  for(const [name,status] of [['expected_byes','bye'],['expected_forfeits','forfeit'],['expected_awarded','awarded']])if(expected[name]!==undefined)assert.equal(games.filter(g=>g.status===status).length,expected[name],file);
  for(const [name,status] of [['expected_cancelled_canonical','cancelled'],['expected_unknown_canonical','unknown'],['expected_unplayed_canonical','unplayed']])if(expected[name]!==undefined)assert.equal(games.filter(g=>g.status===status).length,expected[name],file);
 }
 if(expected.expected_observed_bye_identity){
   const observed=new Map(v.observed_games.map(g=>[g.game.provider_id?.value,g.game]));
   for(const e of expected.expected_observed_bye_identity){
     const g=observed.get(e.game_id);assert.equal(g.status,'bye',file);
     const p=g[e.side].participant;assert.equal(p.state,'value',file);
     if(e.id!==undefined)assert.equal(p.value.provider_id?.value,e.id,file);
     if(e.fide_id!==undefined)assert.equal(p.value.fide_id?.value,e.fide_id,file);
     assert.equal(g[e.side==='first'?'second':'first'].participant.state,'not_applicable',file);
   }
 }
 assert(v.views.every(x=>x.schema_version===2&&x.source.support==='unofficially_supported'&&x.source.input_contract==='unofficial_provider_envelope'&&x.source.authority==='derived_provisional'));
 if(expected.expected_partial_quarantined!==null&&expected.expected_partial_quarantined!==undefined){
   const p=node.parsePartialChessComRoom(bytes);
   assert.equal(p.quarantined.length,expected.expected_partial_quarantined);
   assert.equal(p.accepted_occurrences+p.quarantined.length,p.observed.games.length);
   assert.deepStrictEqual(web.parsePartialChessComRoom(bytes),p);
 }
}
let count=0;
const tmp=mkdtempSync(path.join(tmpdir(),'plyresults-room-scale.'));
try{
 for(const e of manifest.fixtures){
  const f=path.join(root,'fixtures/room',e.name),b=readFileSync(f);
  assert.equal(b.length,e.bytes);assert.equal(createHash('sha256').update(b).digest('hex'),e.sha256);
  check(f,b,e);count++;
 }
 for(const e of generateRoomScaleFixtures()){
  const f=path.join(tmp,e.label+'.json'),b=Buffer.from(JSON.stringify(e.data));
  writeFileSync(f,b);check(f,b,e.expected);count++;
 }
 console.log(`PASS: ${count} room manifest/scale cases, SHA-bound fixtures and native/Node/Web exact parity`);
}finally{rmSync(tmp,{recursive:true,force:true});}
