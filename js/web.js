import wasmInit, { initSync as wasmInitSync } from './plyresults_bg.js';
import { createApi, PlyResultsError, SCHEMA_VERSION, TOURNAMENT_SCHEMA_VERSION } from './core.js';

let initialized = false;
let initPromise = null;

/**
 * Initialize the WASM module in browser/edge environments.
 * Pass no arguments to load the co-located `plyresults_bg.wasm`, or supply a
 * `URL`, `Response`, `Uint8Array`, `ArrayBuffer`, or `WebAssembly.Module`.
 */
export async function init(moduleOrPath) {
  if (initialized) {
    return;
  }
  if (!initPromise) {
    initPromise = Promise.resolve(
      moduleOrPath === undefined
        ? wasmInit({ module_or_path: new URL('./plyresults_bg.wasm', import.meta.url) })
        : wasmInit({ module_or_path: moduleOrPath }),
    ).then(() => {
      initialized = true;
    });
  }
  return initPromise;
}

/**
 * Synchronously initialize the WASM module from a `Uint8Array`, `ArrayBuffer`,
 * or compiled `WebAssembly.Module`.
 */
export function initSync(moduleOrBytes) {
  if (initialized) {
    return;
  }
  wasmInitSync({ module: moduleOrBytes });
  initialized = true;
}

const api = createApi(() => {
  if (!initialized) {
    throw new PlyResultsError(
      'invalid_input',
      'PlyResults WASM module is not initialized; call await init() or initSync(bytes) first',
      'wasm_not_initialized',
    );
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
