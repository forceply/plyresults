export const SCHEMA_VERSION: 1;
export const TOURNAMENT_SCHEMA_VERSION: 2;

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
export type PairingStatus = 'played' | 'unplayed' | 'bye' | 'unpaired' | 'awarded' | 'unknown' | 'forfeit';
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
  black_raw_label?: string;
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
  opponent_raw_label?: string;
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

// Provider-neutral tournament snapshot schema (independent of legacy table schema).
export type Fact<T> =
  | { state: 'missing' } | { state: 'unknown' } | { state: 'not_applicable' }
  | { state: 'value'; value: T };
/** Omitted scalar facts mean missing; explicit unknown/not-applicable and values are never omitted. */
export function factOrMissing<T>(fact?: Fact<T>): Fact<T>;
export type TournamentProvider = 'chess_results' | 'chess_com' | 'lichess' | 'fide_trf' | 'swiss_manager';
/** ForcePly parser admission tier, neither endorsement nor source fact authority. */
export type SupportLevel = 'officially_supported' | 'unofficially_supported' | 'experimental';
/** Parser input format, not the acquisition path or permission of a particular payload. */
export type ProviderInputContract = 'documented_provider_export' | 'unofficial_provider_envelope' | 'unspecified';
export type ProviderParserEvidence = 'qualified_within_scope' | 'limited' | 'not_implemented' | 'unknown';
export type Authority = 'official_published' | 'source_reported' | 'derived_provisional';
export type Coverage = 'unknown' | 'partial' | 'complete';
export interface ProviderSupport {
  provider: TournamentProvider; level: SupportLevel; input_contract: ProviderInputContract; parser_evidence: ProviderParserEvidence; scope: string; fetch_supported: false;
}
export interface ChessResultsContext {
  retain_provider_details?: boolean; reference?: ChessResultsRef | null; revision?: string | null; observed_at?: string | null;
}
export interface SourceEvidence {
  chess_results_reference: ChessResultsRef | null; support: SupportLevel; input_contract: ProviderInputContract; provider: TournamentProvider; event_id?: Fact<string>; section_id?: Fact<string>;
  revision?: Fact<string>; observed_at?: Fact<string>; published_update?: Fact<string>;
  authority: Authority; coverage: Coverage;
}
export type IdentityNamespace = 'chess_results_start_number' | 'chess_com_username' | 'chess_com_player_id' | 'lichess_user' | 'fide_trf_seed' | 'swiss_manager_start_number';
export interface Participant {
  team_name?: Fact<string>;
  kind: EventKind; name?: Fact<string>; provider_id?: Fact<string>; id_namespace?: Fact<IdentityNamespace>;
  fide_id?: Fact<string>; title?: Fact<string>; rating?: Fact<string>; federation?: Fact<string>;
  club_or_city?: Fact<string>;
}
export interface ScheduleTime { timestamp?: Fact<string>; end_timestamp?: Fact<string>; date?: Fact<string>; time?: Fact<string>; timezone?: Fact<string> }
export type RoundStatus = 'finished' | 'not_finished' | 'scheduled' | 'live' | 'cancelled' | 'postponed';
export interface Round {
  provider_id?: Fact<string>; alternate_id?: Fact<string>;
  order: number; identifier?: Fact<string>; label?: Fact<string>;
  scheduled: ScheduleTime; status?: Fact<RoundStatus>;
}
export type GameOutcome = 'white_win' | 'black_win' | 'draw';
export interface ExactDecimal { coefficient: string; scale: number }
export interface ScoreText { raw: string; decimal?: Fact<ExactDecimal> }
export type GameStatus = PairingStatus | 'live' | 'withdrawn' | 'cancelled' | 'postponed';
export interface Side { raw_label?: Fact<string>; participant?: Fact<Participant>; color?: Fact<BoardColor>; points?: Fact<ScoreText> }
export interface Game {
  provider_id?: Fact<string>;
  board?: Fact<string>; first: Side; second: Side; status: GameStatus;
  result?: Fact<string>; outcome?: Fact<GameOutcome>;
}
export interface TeamMatch {
  table?: Fact<string>; first: Side; second: Side; first_match_points?: Fact<ScoreText>;
  second_match_points?: Fact<ScoreText>; result?: Fact<string>; status: GameStatus;
  games: Game[]; board_coverage: Coverage;
}
export interface StandingColumn { key: string; label: string; meaning?: Fact<string> }
export interface Standing {
  participant: Participant; rank?: Fact<string>; rank_shared: boolean;
  match_points?: Fact<ScoreText>; game_points?: Fact<ScoreText>; values: Fact<ScoreText>[];
}
export interface StartingEntry { participant: Participant; values: Fact<ScoreText>[] }
export interface RoundPairings { round: Round; games: Game[]; matches: TeamMatch[] }
export interface HistoryEntry { round: Round; game: Game }
export type TournamentView =
  | { kind: 'standings'; participant_kind: EventKind; columns: StandingColumn[]; rows: Standing[];
      match_points_meaning?: Fact<string>; game_points_meaning?: Fact<string> }
  | { kind: 'starting_list'; participant_kind: EventKind; columns: StandingColumn[]; rows: StartingEntry[] }
  | { kind: 'pairings'; participant_kind: EventKind; rounds: RoundPairings[] }
  | { kind: 'schedule'; rounds: Round[] }
  | { kind: 'player_history'; subject: Participant; entries: HistoryEntry[] };
export type ProviderDetails =
  | { provider: 'chess_results'; sheet: ParsedSheet; reference: ChessResultsRef | null }
  | { provider: 'chess_com_derived'; sheet: ParsedSheet };
export interface TimeControlStage {
  initial_seconds: number; increment_seconds: number | null; moves: number | null;
}
export interface TimeControl { stages: TimeControlStage[]; compact: string; }
export interface TournamentSnapshot {
  schema_version: 2; omitted_provider_detail: boolean; source: SourceEvidence; title?: Fact<string>; metadata: SheetMetadata;
  time_control?: Fact<TimeControl>; view: TournamentView; provider_details: ProviderDetails | null; warnings: ParseWarning[];
}
export function providerSupport(): ProviderSupport[];
/** Normalize a standalone source clock label without downloading or parsing a tournament.
 * Unknown input formats are unknown, and absent input is missing.
 * Keep the original raw label as the fallback display. */
export function normalizeTimeControl(raw: string | null | undefined, provider: TournamentProvider): Fact<TimeControl>;
export type RoomCapabilityFormat = 'individual_swiss' | 'individual_round_robin' | 'individual_match_knockout' | 'team_match' | 'team_swiss_round_robin' | 'any';
export type RoomCapabilityKind = 'observed_tables' | 'observed_points' | 'provisional_ranking' | 'attested_match_points' | 'official_ranking' | 'live_transport';
export type RoomCapabilityEvidence = 'verified' | 'experimental' | 'unsupported';
export interface RoomCapability {
  format: RoomCapabilityFormat;
  capability: RoomCapabilityKind;
  evidence: RoomCapabilityEvidence;
  scope: string;
}
/** Scope-specific parser evidence, never a provider transport/official-ranking guarantee. */
export function chesscomRoomCapabilities(): RoomCapability[];

export function parseTournamentXlsx(bytes: BinaryInput, kind?: TableKind | null,
  context?: ChessResultsContext, limits?: ParseLimitsInput): TournamentSnapshot;

export interface MergedTournamentPairings { snapshot: TournamentSnapshot; report: MergeReport }
export function parseTournamentTeamPairingsWithBoards(team: BinaryInput, boards: BinaryInput, context?: ChessResultsContext, limits?: ParseLimitsInput): MergedTournamentPairings;

/** Experimental: caller-supplied room facts, synthetic evidence only. No live transport. */
export type RoomViewKind = 'standings' | 'starting_list' | 'pairings' | 'schedule';
export interface ExperimentalRoomContext {
  requested_views?: RoomViewKind[] | null; include_observations?: boolean;
  retain_provider_details?: boolean; event_id?: string | null; section_id?: string | null; revision?: string | null; observed_at?: string | null;
}
export interface RoomLimits {
  max_json_bytes: number; max_games: number; max_players: number; max_rounds: number;
  max_field_bytes: number; max_projected_bytes: number;
}
export interface RoomDerivationInfo {
  authoritative: false; complete_scope: boolean; ranking_basis: string; scoring_basis: string;
  format: string | null; website: string | null; fide_rated: boolean | null;
  start_ms: number | null; end_ms: number | null;
}
export interface ChessComGameMetadata {
  sourceWhiteName?: string | null; sourceBlackName?: string | null;
}
export interface ChessComPlayer {
  id?: string | null;
  username: string; name: string | null; fideId: string | null; rating: number | null;
  elo: number | null; eloClassical: number | null; fideRating: number | null;
  title: string | null; federation: string | null; fed: string | null; team: string | null;
}
export interface ChessComRoomGame {
  id: string | null; roomId?: string | null; roundId: string | null; roundSlug: string | null; slug?: string | null;
  board: number | null; table: number | null; whiteId?: string | null; blackId?: string | null;
  white: ChessComPlayer; black: ChessComPlayer; whiteElo: number | null; blackElo: number | null;
  whiteTitle?: string | null; blackTitle?: string | null;
  whiteTeam: string | null; blackTeam: string | null;
  result: string | null; status: string | null; termination?: string | null; metadata?: ChessComGameMetadata | null;
}
export interface ChessComRound {
  id: string | null; roomId?: string | null; slug: string | null; name: string | null; startAt: string | null;
  endAt: string | null; roundNumber: number | null; finished: boolean | null;
}
export interface ChessComRoom {
  id?: string | null; slug?: string | null;
  name: string; eventName: string | null; indexName?: string | null; eventType: string | null; format: string | null;
  status: string | null; scoring: string | null; tiebreaks?: string[]; tiebreaksOverride?: string | null;
  expectedBoards: number | null; complete: boolean | null;
  timeControl: string | null; timeControls: string | null; venue: string | null; location: string | null;
  website: string | null; officialUrl?: string | null; chessResultsUrls?: string[];
  fideRated: boolean | null; startTime: number | null; startDate: number | null;
  endTime: number | null; endDate: number | null; startAt: string | null; endAt: string | null;
  players: ChessComPlayer[]; rounds: ChessComRound[]; games: ChessComRoomGame[];
}
export interface ObservedGame {
  round_id?: Fact<string>; round_slug?: Fact<string>; table?: Fact<string>;
  first_team?: Fact<string>; second_team?: Fact<string>; game: Game;
}
export interface ExperimentalRoomSnapshot {
  observed_games: ObservedGame[] | null;
  views: TournamentSnapshot[]; observed: ChessComRoom | null; derivation: RoomDerivationInfo;
  observed_participants: Participant[] | null; observed_rounds: Round[] | null; warnings: ParseWarning[];
}
/** Input is a caller-supplied minimal room JSON snapshot, not a website URL. */
export function parseExperimentalChessComRoom(bytes: BinaryInput, context?: ExperimentalRoomContext,
  limits?: Partial<RoomLimits>): ExperimentalRoomSnapshot;

/** Opt-in experimental partial observations; raw source remains complete. */
export type RoomConflict = "conflicting_duplicate_game" | "ambiguous_round_reference" | "self_pairing" | "same_team_game" | "conflicting_team_affiliation" | "conflicting_player_identity";
export type RoomGameIdentityScope = "room" | "resolved_round";
export interface QuarantinedRoomGame { occurrence_index: number; reason: RoomConflict; }
export interface PartialRoomObservation {
  observed: ChessComRoom;
  game_identity_scope: RoomGameIdentityScope;
  tables: {
    schema_version: number;
    derivation: RoomDerivationInfo;
    standings: StandingsTable;
    pairings: {kind: "individual"; table: IndividualPairingsTable} | {kind: "team"; table: PairingsTable};
    warnings: ParseWarning[];
  };
  accepted_occurrences: number;
  coalesced_occurrences: number[];
  quarantined: QuarantinedRoomGame[];
}
/** Caller-provided bounded room snapshot only; no transport. */
export function parsePartialChessComRoom(bytes: BinaryInput, limits?: Partial<RoomLimits>, identityScope?: RoomGameIdentityScope): PartialRoomObservation;

/** Bounded metadata-only catalogue classification, not a transport or ranking certificate. */
export interface CatalogueLimits {
  max_json_bytes: number;
  max_children: number;
  max_field_bytes: number;
}
export type CatalogueKind = "index" | "room" | "unknown";
export type CatalogueScope = "detail" | "summary" | "unspecified";
export type CompetitionKind = "team" | "individual" | "unknown" | "conflicting";
export interface CatalogueIdentity {
  id: string | null; slug: string; name: string;
  start_date: number | null; start_time: number | null; start_at: string | null;
  end_date: number | null; end_time: number | null; end_at: string | null;
  status: string | null; source_type: string | null; event_type: string | null; format: string | null;
  expected_boards: number | null; competition: CompetitionKind;
}
export interface CatalogueObservation {
  provider: "chess_com"; kind: CatalogueKind; scope: CatalogueScope; identity: CatalogueIdentity | null;
  children: CatalogueIdentity[] | null;
  advertised_room_ids: string[] | null;
}
/** A child room is not a playable round. Missing metadata remains unknown. */
export function classifyChessComCatalogue(bytes: BinaryInput, limits?: Partial<CatalogueLimits>): CatalogueObservation;
