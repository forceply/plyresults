import { readFileSync } from 'node:fs';
import { initSync as wasmInitSync } from './plyresults_bg.js';
import { createApi, PlyResultsError, SCHEMA_VERSION, TOURNAMENT_SCHEMA_VERSION } from './core.js';

let initialized = false;

/**
 * Synchronously initialize the WASM module from the co-located `plyresults_bg.wasm`
 * binary (or a caller-supplied `Uint8Array` / `WebAssembly.Module`).
 * Idempotent: subsequent calls are no-ops.
 */
export function initSync(moduleOrBytes) {
  if (initialized) {
    return;
  }
  const source =
    moduleOrBytes ?? readFileSync(new URL('./plyresults_bg.wasm', import.meta.url));
  wasmInitSync({ module: source });
  initialized = true;
}

/**
 * Async initialization alias matching the web entrypoint API.
 */
export async function init(moduleOrBytes) {
  initSync(moduleOrBytes);
}

const api = createApi(() => {
  if (!initialized) {
    initSync();
  }
});

export { PlyResultsError, SCHEMA_VERSION, TOURNAMENT_SCHEMA_VERSION };
export const {
  factOrMissing,
  providerSupport,
  normalizeTimeControl,
  chesscomRoomCapabilities,
  parseTournamentXlsx,
  parseTournamentTeamPairingsWithBoards,
  classifyChessComCatalogue,
  parseExperimentalChessComRoom,
  parsePartialChessComRoom,
  defaultParseLimits,
  readXlsxSheet,
  parseXlsxStandings,
  parseXlsxStartingList,
  parseXlsxTeamPairings,
  parseXlsxBoardPairings,
  parseXlsxIndividualPairings,
  parseXlsxRoundSchedule,
  parseXlsxPlayerHistory,
  parseXlsxAs,
  parseXlsxAuto,
  mergePairingsWithBoards,
  cleanTeamName,
  isAllowedChessResultsHost,
  classifyExportResponse,
  parseChessResultsUrl,
  buildChessResultsExportUrl,
  deriveRoundScheduleFromPairings,
  deriveTeamSchedule,
  derivePlayerScheduleFromTeamPairings,
  derivePlayerScheduleFromIndividualPairings,
} = api;
