import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import vm from 'node:vm';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import * as nodeApi from '../pkg/node.js';
import * as webApi from '../pkg/web.js';

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const fixturesDir = path.join(rootDir, 'fixtures', 'admitted');
const manifest = JSON.parse(readFileSync(path.join(fixturesDir, 'manifest.json'), 'utf8'));

// Initialize web API explicitly from the co-located wasm binary (mirrors browser/edge initSync)
const wasmBytes = readFileSync(path.join(rootDir, 'pkg', 'plyresults_bg.wasm'));
assert(WebAssembly.validate(wasmBytes), 'WASM binary must validate');
webApi.initSync(wasmBytes);

// Build native oracle CLI once
execFileSync('cargo', ['build', '--locked', '--features', 'room-json', '--example', 'native_oracle_cli'], {
  cwd: rootDir,
  stdio: 'inherit',
});
const nativeBin = path.join(
  process.env.CARGO_TARGET_DIR ? path.resolve(rootDir, process.env.CARGO_TARGET_DIR) : path.join(rootDir, 'target'),
  'debug',
  'examples',
  process.platform === 'win32' ? 'native_oracle_cli.exe' : 'native_oracle_cli',
);

function runNative(args, stdinBuf) {
  const out = execFileSync(nativeBin, args, {
    cwd: rootDir,
    encoding: 'utf8',
    input: stdinBuf,
  }).trim();
  return JSON.parse(out);
}

function invokeJs(api, op, bytes, limits) {
  try {
    let value;
    switch (op) {
      case 'read_sheet':
        value = api.readXlsxSheet(bytes, limits);
        break;
      case 'standings':
        value = api.parseXlsxStandings(bytes, limits);
        break;
      case 'starting_list':
        value = api.parseXlsxStartingList(bytes, limits);
        break;
      case 'team_pairings':
        value = api.parseXlsxTeamPairings(bytes, limits);
        break;
      case 'board_pairings':
        value = api.parseXlsxBoardPairings(bytes, limits);
        break;
      case 'individual_pairings':
        value = api.parseXlsxIndividualPairings(bytes, limits);
        break;
      case 'round_schedule':
        value = api.parseXlsxRoundSchedule(bytes, limits);
        break;
      case 'player_history':
        value = api.parseXlsxPlayerHistory(bytes, limits);
        break;
      case 'auto':
        value = api.parseXlsxAuto(bytes, limits);
        break;
      default:
        throw new Error(`unknown op ${op}`);
    }
    return { ok: true, value };
  } catch (err) {
    assert(err instanceof api.PlyResultsError, `Expected PlyResultsError, got ${err}`);
    return { ok: false, error: err.toJSON() };
  }
}

let checked = 0;

// 1. Default limits exact parity
const nativeLimits = runNative(['default_limits']);
assert.deepStrictEqual(nodeApi.defaultParseLimits(), nativeLimits.value);
assert.deepStrictEqual(webApi.defaultParseLimits(), nativeLimits.value);
checked++;

// 2. All admitted fixtures (valid + adversarial) exact output and error parity
for (const entry of manifest.fixtures) {
  const fullPath = path.join(fixturesDir, entry.name);
  const bytes = readFileSync(fullPath);
  const sha = createHash('sha256').update(bytes).digest('hex');
  assert.strictEqual(sha, entry.sha256, `Checksum mismatch for ${entry.name}`);

  const nativeRes = runNative([entry.op, fullPath]);
  const nodeRes = invokeJs(nodeApi, entry.op, bytes);
  const webRes = invokeJs(webApi, entry.op, bytes);

  assert.strictEqual(nativeRes.ok, entry.expect_ok, `Unexpected ok for ${entry.name}`);
  assert.deepStrictEqual(nodeRes, nativeRes, `Node WASM diverged from native on ${entry.name}`);
  assert.deepStrictEqual(webRes, nativeRes, `Web WASM diverged from native on ${entry.name}`);
  if (!entry.expect_ok && entry.expected_code) {
    assert.strictEqual(nodeRes.error.code, entry.expected_code, `Error code mismatch for ${entry.name}`);
  }
  checked++;

  // For valid semantic tables, also verify parseXlsxAuto and parseXlsxAs parity
  if (entry.expect_ok && entry.op !== 'read_sheet') {
    const nativeAuto = runNative(['auto', fullPath]);
    const nodeAuto = invokeJs(nodeApi, 'auto', bytes);
    const webAuto = invokeJs(webApi, 'auto', bytes);
    assert.deepStrictEqual(nodeAuto, nativeAuto, `Auto parity failed on ${entry.name}`);
    assert.deepStrictEqual(webAuto, nativeAuto, `Web auto parity failed on ${entry.name}`);

    const nativeAs = runNative(['as', fullPath, entry.op]);
    const nodeAs = { ok: true, value: nodeApi.parseXlsxAs(bytes, entry.op) };
    assert.deepStrictEqual(nodeAs, nativeAs, `parseXlsxAs parity failed on ${entry.name}`);
    checked += 2;
  }
}

// 3. Board merge + schedule derivation exact parity
{
  const teamPath = path.join(fixturesDir, 'team-pairings-art2.xlsx');
  const boardPath = path.join(fixturesDir, 'board-pairings-art3.xlsx');
  const nativeMerged = runNative(['merge', teamPath, boardPath, 'Poland', 'Nowak, Piotr']);
  const teamTable = nodeApi.parseXlsxTeamPairings(readFileSync(teamPath));
  const boardTable = nodeApi.parseXlsxBoardPairings(readFileSync(boardPath));
  const merged = nodeApi.mergePairingsWithBoards(teamTable, boardTable);
  const jsOut = {
    ok: true,
    value: {
      table: merged.table,
      report: merged.report,
      team_schedule: nodeApi.deriveTeamSchedule(merged.table, 'Poland'),
      player_schedule: nodeApi.derivePlayerScheduleFromTeamPairings(merged.table, 'Nowak, Piotr'),
      round_schedule: nodeApi.deriveRoundScheduleFromPairings(merged.table),
    },
  };
  assert.deepStrictEqual(jsOut, nativeMerged, 'Board merge + derived schedules diverged from native');
  checked++;
}

// 4. Individual schedule derivation parity
{
  const indivPath = path.join(fixturesDir, 'individual-pairings-art2.xlsx');
  const nativeSched = runNative(['indiv_schedule', indivPath, 'Beta, Second']);
  const indiv = nodeApi.parseXlsxIndividualPairings(readFileSync(indivPath));
  const jsSched = {
    ok: true,
    value: nodeApi.derivePlayerScheduleFromIndividualPairings(indiv, 'Beta, Second'),
  };
  assert.deepStrictEqual(jsSched, nativeSched, 'Individual schedule derivation diverged from native');
  checked++;
}

// 5. Provider helpers & export classification parity
{
  const domain = ['chess-results', 'com'].join('.');
  for (const host of [domain, `s1.${domain}`, `evil-${domain}`, '127.0.0.1']) {
    const nat = runNative(['allowed_host', host]).value;
    assert.strictEqual(nodeApi.isAllowedChessResultsHost(host), nat);
  }
  const url = `https://s1.${domain}/tnr1470206.aspx?lan=1&art=3&rd=2`;
  const natRef = runNative(['parse_url', url]);
  assert.deepStrictEqual(nodeApi.parseChessResultsUrl(url), natRef.value);
  for(const lan of ['0','-1','0&lan=1','invalid']){
    const u=`https://${domain}/tnr123.aspx?art=1&lan=${lan}`;
    const expected=runNative(['parse_url',u]);
    for(const api of [nodeApi,webApi]){
      let actual;try{actual={ok:true,value:api.parseChessResultsUrl(u)}}catch(e){actual={ok:false,error:e.toJSON()}}
      assert.deepStrictEqual(actual,expected);
      if(actual.ok) assert.equal(api.buildChessResultsExportUrl(actual.value),runNative(['build_url',JSON.stringify(actual.value)]).value);
    }
  }
  const natBuilt = runNative(['build_url', JSON.stringify(natRef.value)]);
  assert.strictEqual(nodeApi.buildChessResultsExportUrl(natRef.value), natBuilt.value);

  const html = Buffer.from('<html>Record not found</html>');
  const natClass = runNative(['classify_export', 'text/html; charset=utf-8'], html);
  let jsClass;
  try {
    nodeApi.classifyExportResponse('text/html; charset=utf-8', html);
    jsClass = { ok: true, value: true };
  } catch (e) {
    jsClass = { ok: false, error: e.toJSON() };
  }
  assert.deepStrictEqual(jsClass, natClass);
  checked++;
}

console.log(`PASS: ${checked} native == Node WASM == Web WASM parity checks succeeded across ${manifest.fixtures.length} admitted fixtures.`);

// Unified model parity: exact native, Node and Web output, both lean and full.
let canonicalChecks=0;
const capture = (fn) => { try { return {ok:true,value:fn()}; } catch(e) { return {ok:false,error:e.toJSON()}; } };
const supports=runNative(['provider_support']);
for(const api of [nodeApi,webApi]) {
  const support=api.providerSupport();
  assert.deepStrictEqual(support,supports.value);
  assert.deepStrictEqual(support.map(({provider,level,input_contract,parser_evidence,fetch_supported})=>[provider,level,input_contract,parser_evidence,fetch_supported]),[
    ['chess_results','officially_supported','documented_provider_export','qualified_within_scope',false],
    ['chess_com','unofficially_supported','unofficial_provider_envelope','qualified_within_scope',false],
    ['lichess','experimental','unspecified','not_implemented',false],
    ['fide_trf','experimental','unspecified','not_implemented',false],
    ['swiss_manager','experimental','unspecified','not_implemented',false],
  ]);
  const cr=api.parseTournamentXlsx(readFileSync(path.join(fixturesDir,'team-standings-annotated.xlsx')));
  assert.equal(cr.schema_version,2);
  assert.equal(cr.source.support,'officially_supported');
  assert.equal(cr.source.input_contract,'documented_provider_export');
  assert.equal(cr.source.authority,'source_reported');
  const cc=api.parseExperimentalChessComRoom(readFileSync(path.join(rootDir,'fixtures','room','individual.json')));
  for(const snapshot of cc.views){
    assert.equal(snapshot.schema_version,2);
    assert.equal(snapshot.source.support,'unofficially_supported');
    assert.equal(snapshot.source.input_contract,'unofficial_provider_envelope');
    assert.equal(snapshot.source.authority,'derived_provisional');
  }
}
const scoped=runNative(['room_capabilities']);
for(const api of [nodeApi,webApi]) assert.deepStrictEqual(api.chesscomRoomCapabilities(),scoped.value);
canonicalChecks+=2;
for(const entry of manifest.fixtures){
  if(entry.op==='read_sheet') continue;
  const f=path.join(fixturesDir,entry.name);const bytes=readFileSync(f);
  for(const retain of [false,true]){
    const ctx={retain_provider_details:retain};
    const expected=runNative(['canonical',f,entry.op,JSON.stringify(ctx)]);
    for(const api of [nodeApi,webApi]) {
      const actual=capture(()=>api.parseTournamentXlsx(bytes,entry.op,ctx));
      assert.deepStrictEqual(actual,expected,`Canonical parity ${entry.name} ${retain}`);
      if(actual.ok&&retain) assert.deepStrictEqual(actual.value.provider_details.sheet,api.parseXlsxAs(bytes,entry.op));
    }
    canonicalChecks++;
  }
}
for(const {name:filenameName} of JSON.parse(readFileSync(path.join(rootDir,'fixtures','room','manifest.json'))).fixtures) {
  const name=filenameName;const filename=path.join(rootDir,'fixtures','room',name);const bytes=readFileSync(filename);
  for(const retain of [false,true]){
    const ctx={retain_provider_details:retain,include_observations:true};const expected=runNative(['canonical_room',filename,JSON.stringify(ctx)]);
    for(const api of [nodeApi,webApi]) assert.deepStrictEqual(capture(()=>api.parseExperimentalChessComRoom(bytes,ctx)),expected,`Room parity ${name} ${retain}`);
    canonicalChecks++;
  }
}
{
 const team=path.join(fixturesDir,'team-pairings-art2.xlsx'),board=path.join(fixturesDir,'board-pairings-art3.xlsx');
 const ctx={retain_provider_details:true},expected=runNative(['canonical_merge',team,board,JSON.stringify(ctx)]);
 for(const api of [nodeApi,webApi]) assert.deepStrictEqual(capture(()=>api.parseTournamentTeamPairingsWithBoards(readFileSync(team),readFileSync(board),ctx)),expected);
 canonicalChecks++;
}
{
 const filename=path.join(rootDir,'fixtures','room','individual.json');const bytes=readFileSync(filename);
 const ctx={requested_views:['standings']};const expected=runNative(['canonical_room',filename,JSON.stringify(ctx)]);
 for(const api of [nodeApi,webApi]) {const actual=api.parseExperimentalChessComRoom(bytes,ctx);assert.deepStrictEqual(actual,expected.value);assert.equal(actual.observed_games,null);assert.deepStrictEqual(api.factOrMissing(undefined),{state:'missing'});}
 canonicalChecks++;
}
console.log(`PASS: ${canonicalChecks} canonical native == Node WASM == Web WASM parity cases.`);

// Byte views and genuine ArrayBuffers from another realm; reject forged brands.
{
 const b=readFileSync(path.join(fixturesDir,'team-standings-annotated.xlsx'));
 const foreign=vm.runInNewContext('Uint8Array.from(bytes)',{bytes:b});
 const expected=nodeApi.parseTournamentXlsx(b);
 for(const api of [nodeApi,webApi]){
  for(const input of [foreign,foreign.buffer,new DataView(b.buffer,b.byteOffset,b.byteLength)]) assert.deepStrictEqual(api.parseTournamentXlsx(input),expected);
  for(const fake of [{[Symbol.toStringTag]:'ArrayBuffer'},Object.create(ArrayBuffer.prototype),{},null,1]) assert.throws(()=>api.parseTournamentXlsx(fake),e=>e.code==='invalid_input'&&e.detail==='invalid_bytes_input');
 }
 console.log('PASS: cross-realm binary buffers/views and forged brands');
}

for (const api of [nodeApi,webApi]) {
  const input=readFileSync(path.join(fixturesDir,'individual-unpaired-art2.xlsx'));
  const games=api.parseTournamentXlsx(input,'individual_pairings').view.rounds[0].games;
  assert.deepStrictEqual(games.map(g=>g.status),['unpaired','unpaired','unpaired','unknown','bye','unplayed','played','forfeit']);
  for(const g of games.slice(0,3)){
    assert.equal(g.second.participant.state,'not_applicable');
    assert.equal(g.second.raw_label.state,'value');
    assert.equal(g.result.value,'0');
    assert.equal(g.outcome.state,'not_applicable');
  }
  const legacy=api.parseChessResultsUrl('https://s1.chess-results.com/tnrWZ.aspx?lan=10&tno=123456');
  assert.equal(legacy.tnr,'123456');
}
console.log('PASS: explicit unpaired vs bye and legacy source URL semantics');

{
 const data=new TextEncoder().encode(JSON.stringify({room:{name:'Synthetic',eventType:'swiss',scoring:'1-1/2'},rounds:[{id:1,slug:'1'}],games:[{id:1,roundId:1,white:{id:1,name:'A',title:' '},black:{id:2,name:'B',title:''},termination:'Unplayed',result:'0-1'},{id:2,roundId:1,white:{id:3,name:'C'},black:{id:4,name:'D'},termination:'Unplayed',result:'1/2-1/2'}]}));
 for(const api of [nodeApi,webApi]){
   const res=api.parseExperimentalChessComRoom(data,{include_observations:true});
   assert.deepStrictEqual(res.observed_games.map(g=>g.game.status),['forfeit','awarded']);
   assert(res.observed_games.every(g=>g.game.outcome.state==='not_applicable'));
 }
}

const clockCases=[
 ['chess_com','180'],['chess_com','180+2'],['chess_com','95+0'],['chess_com','40/5400:1800+30'],
 ['chess_com','5400:40+30;1800+30'],['chess_com','4294967296'],['chess_com','180+4294967296'],
 ['chess_com','0'],['chess_com','?'],['chess_com','*180'],['chess_com','180:300'],['chess_com',' '.repeat(257)],
 ['chess_com',''],['chess_com',null],['chess_com','é'.repeat(129)],
 ['chess_results','90 min + 30 sec'],['chess_results','90 Minuten + 30 Sekunden'],['chess_results','90 minutos + 30 segundos'],
 ['chess_results','90 мин + 30 сек'],['chess_results','90 דקות + 30 שניות'],['chess_results','90 minutes + 30 secondes'],
 ['chess_results','90min+30sec'],['chess_results','90 min + 0 sec'],['chess_results','1 h'],
 ['chess_results','3+2'],['chess_results','4294967295 min'],['chess_results','90 min + 30 sec/move'],
 ['lichess','180'],['fide_trf','180'],['swiss_manager','180']
];
for (const [provider,raw] of clockCases) {
 const expected=runNative(['normalize_time_control',provider,JSON.stringify(raw)]).value;
 for (const api of [nodeApi,webApi]) assert.deepStrictEqual(api.normalizeTimeControl(raw,provider),expected);
}
for (const api of [nodeApi,webApi]) {
 assert.equal(api.SCHEMA_VERSION,1);assert.equal(api.TOURNAMENT_SCHEMA_VERSION,2);
 assert.deepStrictEqual(api.normalizeTimeControl('180','chess_com'),{state:'value',value:{stages:[{initial_seconds:180,increment_seconds:0,moves:null}],compact:'3+0'}});
 assert.equal(api.normalizeTimeControl('180+2','chess_com').value.compact,'3+2');
 assert.equal(api.normalizeTimeControl('900+10','chess_com').value.compact,'15+10');
 assert.equal(api.normalizeTimeControl('150+2','chess_com').value.compact,'2m 30s+2s');
 assert.deepStrictEqual(api.normalizeTimeControl('3+2','chess_results'),{state:'unknown'});
 for(const raw of [1,{},[]]) assert.throws(()=>api.normalizeTimeControl(raw,'chess_com'),e=>e.detail==='invalid_time_control_input');
 assert.throws(()=>api.normalizeTimeControl('180','unknown'),e=>e.detail==='invalid_tournament_provider');
 for(const [name,raw,state] of [['individual-standings-time-control-de.xlsx','90 Minuten + 30 Sekunden','value'],['individual-standings-time-control-ambiguous.xlsx','3+2','unknown']]){
  const v=api.parseTournamentXlsx(readFileSync(path.join(fixturesDir,name)));
  assert.equal(v.metadata.time_control,raw);
  assert.equal(v.time_control.state,state);
 }
}
console.log('PASS: '+clockCases.length+' direct clock normalization cases, raw retention and structured errors across native/Node/Web');
