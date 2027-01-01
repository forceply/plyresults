import * as wasm from './plyresults_bg.js';

export const SCHEMA_VERSION = 1;
export const TOURNAMENT_SCHEMA_VERSION = 2;
const missingFact=Object.freeze({state:"missing"});
export function factOrMissing(fact) {return fact===undefined?missingFact:fact;}

/**
 * Structured error matching Rust `plyresults::PlyResultsError`.
 */
export class PlyResultsError extends Error {
  /**
   * @param {string} code
   * @param {string} message
   * @param {string | null} [detail]
   */
  constructor(code, message, detail = null) {
    super(detail ? `${code} (${detail}): ${message}` : `${code}: ${message}`);
    this.name = 'PlyResultsError';
    this.code = code;
    this.rawMessage = message;
    this.detail = detail;
  }

  toJSON() {
    return {
      code: this.code,
      message: this.rawMessage,
      detail: this.detail,
    };
  }
}

function decodeError(err) {
  if (err instanceof PlyResultsError) {
    return err;
  }
  const raw = typeof err === 'string' ? err : err?.message ?? String(err);
  try {
    const parsed = JSON.parse(raw);
    if (parsed && typeof parsed.code === 'string' && typeof parsed.message === 'string') {
      return new PlyResultsError(parsed.code, parsed.message, parsed.detail ?? null);
    }
  } catch {
    // Fall through to generic invalid_input wrapper
  }
  return new PlyResultsError('invalid_input', raw, null);
}

const arrayBufferByteLength = Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, 'byteLength').get;
function toUint8Array(input) {
  if (input instanceof Uint8Array && ArrayBuffer.isView(input)) {
    return input;
  }
  try {
    if (ArrayBuffer.isView(input)) {
      return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
    }
    // The intrinsic brand check accepts genuine buffers from another realm and
    // rejects a forged prototype or Symbol.toStringTag. Unlike instanceof, it
    // has no dependency on the caller's realm. SharedArrayBuffer itself remains
    // outside the BinaryInput contract; its supported views are unchanged.
    arrayBufferByteLength.call(input);
    return new Uint8Array(input);
  } catch {
    throw new PlyResultsError(
      'invalid_input',
      'expected Uint8Array, ArrayBuffer, or ArrayBufferView',
      'invalid_bytes_input',
    );
  }
}

function serializeLimits(limits) {
  if (limits === undefined || limits === null) {
    return undefined;
  }
  return JSON.stringify(limits);
}

export function createApi(ensureReady) {
  function callJson(fn, ...args) {
    ensureReady();
    try {
      return JSON.parse(fn(...args));
    } catch (err) {
      throw decodeError(err);
    }
  }

  return {
    SCHEMA_VERSION,
    TOURNAMENT_SCHEMA_VERSION,
    factOrMissing,
    PlyResultsError,

    providerSupport() {
      return callJson(wasm.provider_support_json);
    },
    normalizeTimeControl(raw, provider) {
      if (raw !== undefined && raw !== null && typeof raw !== 'string') {
        throw new PlyResultsError('invalid_input','expected source clock label string','invalid_time_control_input');
      }
      if (typeof provider !== 'string' || provider.length > 32) {
        throw new PlyResultsError('invalid_input','unknown tournament provider','invalid_tournament_provider');
      }
      // UTF-16 length > 256 implies UTF-8 length > 256. Avoid copying a huge
      // caller string to WASM; Rust still owns the byte-bound and grammar.
      const bounded = raw != null && raw.length > 256 ? 'x'.repeat(257) : raw ?? undefined;
      return callJson(wasm.normalize_time_control_json, bounded, provider);
    },
    chesscomRoomCapabilities() {
      return callJson(wasm.chesscom_room_capabilities_json);
    },
    parseTournamentXlsx(bytes, kind, context, limits) {
      return callJson(wasm.parse_tournament_xlsx_json, toUint8Array(bytes), kind ?? undefined,
        serializeLimits(context), serializeLimits(limits));
    },
    parseTournamentTeamPairingsWithBoards(team, boards, context, limits) {
      return callJson(wasm.parse_tournament_team_pairings_with_boards_json, toUint8Array(team),
        toUint8Array(boards), serializeLimits(context), serializeLimits(limits));
    },
    classifyChessComCatalogue(bytes, limits) {
      return callJson(wasm.classify_chesscom_catalogue_json, toUint8Array(bytes), serializeLimits(limits));
    },
    parseExperimentalChessComRoom(bytes, context, limits) {
      return callJson(wasm.parse_experimental_chesscom_room_json, toUint8Array(bytes),
        serializeLimits(context), serializeLimits(limits));
    },
    parsePartialChessComRoom(bytes, limits, identityScope) {
      return callJson(wasm.parse_partial_chesscom_room_json, toUint8Array(bytes), serializeLimits(limits), identityScope ?? undefined);
    },
    defaultParseLimits() {
      return callJson(wasm.default_parse_limits_json);
    },

    readXlsxSheet(bytes, limits) {
      return callJson(wasm.read_xlsx_sheet_json, toUint8Array(bytes), serializeLimits(limits));
    },

    parseXlsxStandings(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_standings_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxStartingList(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_starting_list_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxTeamPairings(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_team_pairings_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxBoardPairings(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_board_pairings_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxIndividualPairings(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_individual_pairings_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxRoundSchedule(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_round_schedule_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxPlayerHistory(bytes, limits) {
      return callJson(
        wasm.parse_xlsx_player_history_json,
        toUint8Array(bytes),
        serializeLimits(limits),
      );
    },

    parseXlsxAs(bytes, kind, limits) {
      return callJson(
        wasm.parse_xlsx_as_json,
        toUint8Array(bytes),
        String(kind),
        serializeLimits(limits),
      );
    },

    parseXlsxAuto(bytes, limits) {
      return callJson(wasm.parse_xlsx_auto_json, toUint8Array(bytes), serializeLimits(limits));
    },

    mergePairingsWithBoards(pairings, boards) {
      return callJson(
        wasm.merge_pairings_with_boards_json,
        JSON.stringify(pairings),
        JSON.stringify(boards),
      );
    },

    cleanTeamName(raw) {
      ensureReady();
      return wasm.clean_team_name_wasm(String(raw));
    },

    isAllowedChessResultsHost(host) {
      ensureReady();
      return wasm.is_allowed_chess_results_host_wasm(String(host));
    },

    classifyExportResponse(contentType, bytes) {
      ensureReady();
      try {
        wasm.classify_export_response_wasm(String(contentType), toUint8Array(bytes));
      } catch (err) {
        throw decodeError(err);
      }
    },

    parseChessResultsUrl(url) {
      return callJson(wasm.parse_chess_results_url_json, String(url));
    },

    buildChessResultsExportUrl(reference) {
      ensureReady();
      try {
        return wasm.build_chess_results_export_url_json(JSON.stringify(reference));
      } catch (err) {
        throw decodeError(err);
      }
    },

    deriveRoundScheduleFromPairings(pairings) {
      return callJson(
        wasm.derive_round_schedule_from_pairings_json,
        JSON.stringify(pairings),
      );
    },

    deriveTeamSchedule(pairings, teamName) {
      return callJson(
        wasm.derive_team_schedule_json,
        JSON.stringify(pairings),
        String(teamName),
      );
    },

    derivePlayerScheduleFromTeamPairings(pairings, playerName) {
      return callJson(
        wasm.derive_player_schedule_from_team_pairings_json,
        JSON.stringify(pairings),
        String(playerName),
      );
    },

    derivePlayerScheduleFromIndividualPairings(pairings, playerName) {
      return callJson(
        wasm.derive_player_schedule_from_individual_pairings_json,
        JSON.stringify(pairings),
        String(playerName),
      );
    },
  };
}
