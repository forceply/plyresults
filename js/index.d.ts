export const SCHEMA_VERSION: 1;

export type ErrorCode =
  | 'not_published'
  | 'unsupported_format'
  | 'shape_changed'
  | 'invalid_archive'
  | 'invalid_xml'
  | 'resource_limit'
  | 'invalid_input';

export interface SerializedPlyResultsError {
  code: ErrorCode;
  message: string;
  detail: string | null;
}

export declare class PlyResultsError extends Error {
  readonly code: ErrorCode;
  readonly rawMessage: string;
  readonly detail: string | null;
  constructor(code: ErrorCode, message: string, detail?: string | null);
  toJSON(): SerializedPlyResultsError;
}

export type EventKind = 'team' | 'player';
export type PairingStatus = 'played' | 'unplayed' | 'bye' | 'forfeit';
export type BoardColor = 'white' | 'black' | 'unknown';
export type TableKind =
  | 'standings'
  | 'starting_list'
  | 'team_pairings'
  | 'board_pairings'
  | 'individual_pairings'
  | 'round_schedule'
  | 'player_history';

export interface ParseLimits {
  max_input_bytes: number;
  max_zip_entries: number;
  max_entry_uncompressed_bytes: number;
  max_total_uncompressed_bytes: number;
  max_compression_ratio: number;
  max_shared_strings: number;
  max_xml_depth: number;
  max_xml_events: number;
  max_rows: number;
  max_columns: number;
  max_cell_bytes: number;
  max_total_cell_bytes: number;
}

export type ParseLimitsInput = Partial<ParseLimits>;

export interface ParseWarning {
  code: string;
  message: string;
}

export interface MetadataEntry {
  label: string;
  value: string;
}

export interface SheetMetadata {
  tournament_name: string | null;
  organizer: string | null;
  federation: string | null;
  chief_arbiter: string | null;
  time_control: string | null;
  location: string | null;
  rounds_count: string | null;
  tournament_type: string | null;
  date: string | null;
  fide_event_id: string | null;
  last_update: string | null;
  extra: MetadataEntry[];
}

export interface StandingsColumn {
  key: string;
  label: string;
  meaning: string | null;
}

export interface StandingRow {
  rank: string | null;
  rank_shared: boolean;
  start_no: string | null;
  name: string;
  federation: string | null;
  title: string | null;
  rating: string | null;
  fide_id: string | null;
  club_or_city: string | null;
  match_points: string | null;
  game_points: string | null;
  values: (string | null)[];
}

export interface StandingsTable {
  schema_version: number;
  kind: EventKind;
  title: string | null;
  metadata: SheetMetadata;
  match_points_meaning: string | null;
  game_points_meaning: string | null;
  columns: StandingsColumn[];
  rows: StandingRow[];
  warnings: ParseWarning[];
}

export interface StartingListRow {
  start_no: string | null;
  name: string;
  title: string | null;
  federation: string | null;
  rating: string | null;
  fide_id: string | null;
  club_or_city: string | null;
  values: (string | null)[];
}

export interface StartingListTable {
  schema_version: number;
  kind: EventKind;
  title: string | null;
  metadata: SheetMetadata;
  columns: StandingsColumn[];
  rows: StartingListRow[];
  warnings: ParseWarning[];
}

export interface BoardPairingRow {
  board: string;
  home_title: string | null;
  home_name: string;
  home_rating: string | null;
  home_color: BoardColor;
  away_title: string | null;
  away_name: string;
  away_rating: string | null;
  away_color: BoardColor;
  white_name: string | null;
  black_name: string | null;
  result: string | null;
  status: PairingStatus;
}

export interface TeamPairingRow {
  board: string;
  white_team: string;
  white_team_raw: string;
  white_federation: string | null;
  white_start_no: string | null;
  black_team: string;
  black_team_raw: string;
  black_federation: string | null;
  black_start_no: string | null;
  white_mp: string | null;
  black_mp: string | null;
  white_pts: string | null;
  black_pts: string | null;
  result: string | null;
  status: PairingStatus;
  boards: BoardPairingRow[];
}

export interface PairingRound {
  round: string | null;
  label: string | null;
  date: string | null;
  time: string | null;
  rows: TeamPairingRow[];
}

export interface PairingsTable {
  schema_version: number;
  title: string | null;
  metadata: SheetMetadata;
  rounds: PairingRound[];
  warnings: ParseWarning[];
}

export interface IndividualPairingRow {
  board: string;
  white_start_no: string | null;
  white_title: string | null;
  white_name: string;
  white_federation: string | null;
  white_rating: string | null;
  white_pts: string | null;
  black_start_no: string | null;
  black_title: string | null;
  black_name: string | null;
  black_federation: string | null;
  black_rating: string | null;
  black_pts: string | null;
  result: string | null;
  status: PairingStatus;
}

export interface IndividualPairingRound {
  round: string | null;
  label: string | null;
  date: string | null;
  time: string | null;
  rows: IndividualPairingRow[];
}

export interface IndividualPairingsTable {
  schema_version: number;
  title: string | null;
  metadata: SheetMetadata;
  rounds: IndividualPairingRound[];
  warnings: ParseWarning[];
}

export interface RoundScheduleEntry {
  round: string | null;
  label: string | null;
  date: string | null;
  time: string | null;
}

export interface RoundScheduleTable {
  schema_version: number;
  title: string | null;
  metadata: SheetMetadata;
  entries: RoundScheduleEntry[];
  warnings: ParseWarning[];
}

export interface PlayerHistoryRow {
  round: string;
  board: string | null;
  opponent_start_no: string | null;
  opponent_title: string | null;
  opponent_name: string | null;
  opponent_rating: string | null;
  opponent_federation: string | null;
  opponent_pts: string | null;
  color: BoardColor;
  result: string | null;
  status: PairingStatus;
}

export interface PlayerHistoryTable {
  schema_version: number;
  player_name: string | null;
  title: string | null;
  metadata: SheetMetadata;
  rows: PlayerHistoryRow[];
  warnings: ParseWarning[];
}

export interface ScheduleEntry {
  round_index: number;
  round: string | null;
  round_label: string | null;
  date: string | null;
  time: string | null;
  board: string;
  color: BoardColor;
  opponent: string | null;
  opponent_team: string | null;
  team: string | null;
  result: string | null;
  status: PairingStatus;
}

export interface CompetitorSchedule {
  schema_version: number;
  kind: EventKind;
  name: string;
  entries: ScheduleEntry[];
}

export interface UnmatchedMatchDiagnostic {
  round: string;
  white_team: string;
  black_team: string;
}

export interface AmbiguousMatchDiagnostic {
  round: string;
  white_team: string;
  black_team: string;
  candidate_count: number;
}

export interface MergeReport {
  matched_matches: number;
  unmatched_team_matches: UnmatchedMatchDiagnostic[];
  unmatched_board_matches: UnmatchedMatchDiagnostic[];
  ambiguous_matches: AmbiguousMatchDiagnostic[];
  unmatched_rounds: string[];
}

export interface MergedPairingsResult {
  table: PairingsTable;
  report: MergeReport;
}

export type ParsedSheet =
  | { table_kind: 'standings'; table: StandingsTable }
  | { table_kind: 'starting_list'; table: StartingListTable }
  | { table_kind: 'team_pairings'; table: PairingsTable }
  | { table_kind: 'board_pairings'; table: PairingsTable }
  | { table_kind: 'individual_pairings'; table: IndividualPairingsTable }
  | { table_kind: 'round_schedule'; table: RoundScheduleTable }
  | { table_kind: 'player_history'; table: PlayerHistoryTable };

export interface ChessResultsRef {
  tnr: string;
  art: number;
  round: number | null;
  language: number;
}

export type BinaryInput = Uint8Array | ArrayBuffer | ArrayBufferView;
export type WasmInitSource =
  | RequestInfo
  | URL
  | Response
  | BufferSource
  | WebAssembly.Module;

export function init(moduleOrPath?: WasmInitSource): Promise<void>;
export function initSync(moduleOrBytes?: BufferSource | WebAssembly.Module): void;

export function defaultParseLimits(): ParseLimits;
export function readXlsxSheet(bytes: BinaryInput, limits?: ParseLimitsInput): string[][];
export function parseXlsxStandings(bytes: BinaryInput, limits?: ParseLimitsInput): StandingsTable;
export function parseXlsxStartingList(bytes: BinaryInput, limits?: ParseLimitsInput): StartingListTable;
export function parseXlsxTeamPairings(bytes: BinaryInput, limits?: ParseLimitsInput): PairingsTable;
export function parseXlsxBoardPairings(bytes: BinaryInput, limits?: ParseLimitsInput): PairingsTable;
export function parseXlsxIndividualPairings(
  bytes: BinaryInput,
  limits?: ParseLimitsInput,
): IndividualPairingsTable;
export function parseXlsxRoundSchedule(
  bytes: BinaryInput,
  limits?: ParseLimitsInput,
): RoundScheduleTable;
export function parseXlsxPlayerHistory(
  bytes: BinaryInput,
  limits?: ParseLimitsInput,
): PlayerHistoryTable;
export function parseXlsxAs(
  bytes: BinaryInput,
  kind: TableKind,
  limits?: ParseLimitsInput,
): ParsedSheet;
export function parseXlsxAuto(bytes: BinaryInput, limits?: ParseLimitsInput): ParsedSheet;
export function mergePairingsWithBoards(
  pairings: PairingsTable,
  boards: PairingsTable,
): MergedPairingsResult;
export function cleanTeamName(raw: string): string;
export function isAllowedChessResultsHost(host: string): boolean;
export function classifyExportResponse(contentType: string, bytes: BinaryInput): void;
export function parseChessResultsUrl(url: string): ChessResultsRef;
export function buildChessResultsExportUrl(reference: ChessResultsRef): string;
export function deriveRoundScheduleFromPairings(pairings: PairingsTable): RoundScheduleTable;
export function deriveTeamSchedule(pairings: PairingsTable, teamName: string): CompetitorSchedule;
export function derivePlayerScheduleFromTeamPairings(
  pairings: PairingsTable,
  playerName: string,
): CompetitorSchedule;
export function derivePlayerScheduleFromIndividualPairings(
  pairings: IndividualPairingsTable,
  playerName: string,
): CompetitorSchedule;

/** Bounds on the room JSON and minimal projection. */
export interface RoomLimits {
  max_json_bytes: number;
  max_games: number;
  max_players: number;
  max_rounds: number;
  max_field_bytes: number;
  max_projected_bytes: number;
}
export interface RoomDerivationInfo {
  authoritative: false;
  complete_scope: boolean;
  ranking_basis: string;
  scoring_basis: string;
  format: string | null;
  website: string | null;
  fide_rated: boolean | null;
  start_ms: number | null;
  end_ms: number | null;
}
export type RoomPairings = {kind: "individual"; table: IndividualPairingsTable} | {kind: "team"; table: PairingsTable};
export interface DerivedRoomTables {
  schema_version: number;
  derivation: RoomDerivationInfo;
  standings: StandingsTable;
  starting_list: StartingListTable;
  pairings: RoomPairings;
  schedule: RoundScheduleTable;
  warnings: ParseWarning[];
}
/** Derives non-authoritative tables from bounded UTF-8 JSON bytes. No network. */
export function deriveChessComRoom(bytes: BinaryInput, limits?: Partial<RoomLimits>): DerivedRoomTables;

/** Lean output derived from the same semantic core, avoiding roster/schedule allocations. */
export type DerivedRoomCore = Omit<DerivedRoomTables, "starting_list" | "schedule">;
export function deriveChessComRoomCore(bytes: BinaryInput, limits?: Partial<RoomLimits>): DerivedRoomCore;
