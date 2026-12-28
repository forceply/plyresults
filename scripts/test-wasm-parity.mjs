import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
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
  rootDir,
  'target',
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

// Provider-room derivation: exact full typed DTO and error parity, original synthetic data only.
const roomCases = [
  ['individual.json', undefined],
  ['team.json', undefined],
  ['ambiguous.json', undefined],
  ['individual.json', { max_json_bytes: 3 }],
  ['team.json', { max_games: 1 }],
];
for (const [name, limits] of roomCases) {
  const fixture = path.join(rootDir, 'fixtures', 'room', name);
  for (const op of ['room', 'room_core']) {
    const args = [op, fixture];
    if (limits) args.push(JSON.stringify(limits));
    const expected = runNative(args);
    for (const api of [nodeApi, webApi]) {
      let actual;
      try {
        const derive = op === 'room' ? api.deriveChessComRoom : api.deriveChessComRoomCore;
        actual = { ok: true, value: derive(readFileSync(fixture), limits) };
      } catch (e) {
        assert(e instanceof api.PlyResultsError);
        actual = { ok: false, error: e.toJSON() };
      }
      assert.deepStrictEqual(actual, expected, `Room parity: ${name} ${op}`);
    }
  }
}
console.log('PASS: 10 provider-room native / Node WASM / Web WASM DTO and error parity cases.');
