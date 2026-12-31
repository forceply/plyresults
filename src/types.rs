//! Versioned public DTOs shared across native Rust and generated WASM/TypeScript bindings.

use serde::{Deserialize, Serialize};

/// Current wire/DTO schema version emitted on every top-level table.
pub const SCHEMA_VERSION: u32 = 1;

/// Whether a tournament table represents teams or individual players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// Team tournament (each primary row is a team).
    Team,
    /// Individual tournament (each primary row is a player).
    Player,
}

/// Lifecycle state of a pairing or game result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PairingStatus {
    /// A played game or team match with an explicit published result.
    Played,
    /// Pairing exists, but no result has been published yet.
    Unplayed,
    /// Explicit pairing-allocated or requested bye.
    Bye,
    /// Explicitly not paired; no game score or opponent is implied.
    Unpaired,
    /// Non-played awarded score (e.g. confirmed administrative draw).
    Awarded,
    /// Opponent not published and no explicit bye or unpaired label.
    Unknown,
    /// Explicit forfeit result (for example `+ - -`, `- - +`, `1F - 0F`).
    Forfeit,
}

/// Color assignment on a board or schedule entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoardColor {
    /// White pieces.
    White,
    /// Black pieces.
    Black,
    /// Color was not published in the source table.
    Unknown,
}

/// Non-fatal structured diagnostic attached to a parsed table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseWarning {
    /// Machine-readable warning code.
    pub code: String,
    /// Human-readable description of the condition.
    pub message: String,
}

/// Unclassified metadata key/value line captured above a tournament table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataEntry {
    /// Original label printed before `:`.
    pub label: String,
    /// Trimmed value printed after `:`.
    pub value: String,
}

/// Tournament-level header metadata published above the table grid.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetMetadata {
    /// Tournament title line if published above the table.
    pub tournament_name: Option<String>,
    /// Organizer line if published.
    pub organizer: Option<String>,
    /// Host federation line if published.
    pub federation: Option<String>,
    /// Chief arbiter line if published.
    pub chief_arbiter: Option<String>,
    /// Time control line if published.
    pub time_control: Option<String>,
    /// Location / venue line if published.
    pub location: Option<String>,
    /// Published number of rounds if present.
    pub rounds_count: Option<String>,
    /// Tournament format / system line if published.
    pub tournament_type: Option<String>,
    /// Date range string if published.
    pub date: Option<String>,
    /// FIDE Event ID if published.
    pub fide_event_id: Option<String>,
    /// Last-update timestamp string if published.
    pub last_update: Option<String>,
    /// Additional key/value metadata lines preserved with their original labels.
    pub extra: Vec<MetadataEntry>,
}

/// One displayed standings or starting-list column outside the first-class fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingsColumn {
    /// Stable semantic key (`tb1`..`tbN`, `games`, `plus`, `equal`, `minus`,
    /// `rtg`, `fide_id`, `club`, `sex`, `born`, or `extra{index}`).
    pub key: String,
    /// Visible column header text as published by the tournament.
    pub label: String,
    /// Full tie-break description from the sheet footer annotation, when present.
    pub meaning: Option<String>,
}

/// One ranked team or player row in a standings table.
///
/// Missing or unavailable cells are represented as `None`, distinct from
/// explicit zero values such as `Some("0")`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingRow {
    /// Printed rank (forward-filled across tied rows when printed once per group).
    pub rank: Option<String>,
    /// `true` when this row shares its rank with an adjacent row or inherited
    /// a blank tied-group rank cell.
    pub rank_shared: bool,
    /// Starting rank / pairing number (`SNo` / `No.`).
    pub start_no: Option<String>,
    /// Team name (for team events) or player name (for individual events).
    pub name: String,
    /// Federation code (for example `POL`, `ENG`) when present.
    pub federation: Option<String>,
    /// Skill title (for example `GM`, `IM`) for individual events when present.
    pub title: Option<String>,
    /// Published rating string (preserves `"0"` distinctly from absent `None`).
    pub rating: Option<String>,
    /// FIDE ID when published in the table.
    pub fide_id: Option<String>,
    /// Club or city when published in the table.
    pub club_or_city: Option<String>,
    /// Match points (explicit or resolved via tiebreak annotation). `None` when absent.
    pub match_points: Option<String>,
    /// Game points (explicit or resolved via tiebreak annotation). `None` when absent.
    pub game_points: Option<String>,
    /// Values aligned 1-to-1 with [`StandingsTable::columns`].
    pub values: Vec<Option<String>>,
}

/// Parsed team or individual standings table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingsTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Whether this standings table ranks teams or individual players.
    pub kind: EventKind,
    /// Table heading as published (for example `Final Ranking after 7 Rounds`).
    pub title: Option<String>,
    /// Tournament metadata captured from lines above the table header.
    pub metadata: SheetMetadata,
    /// Annotated meaning when match points came from an annotated `TBn` column.
    pub match_points_meaning: Option<String>,
    /// Annotated meaning when game points came from an annotated `TBn` column.
    pub game_points_meaning: Option<String>,
    /// Secondary columns (tiebreaks, W/D/L, rating, and preserved unknown columns).
    pub columns: Vec<StandingsColumn>,
    /// Ranked rows in published order.
    pub rows: Vec<StandingRow>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One competitor entry in a starting rank list (`art=0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartingListRow {
    /// Starting rank / pairing number (`No.` / `SNo`).
    pub start_no: Option<String>,
    /// Player or team name.
    pub name: String,
    /// Title (`GM`, `IM`, etc.) when published.
    pub title: Option<String>,
    /// Federation code when published.
    pub federation: Option<String>,
    /// Rating string when published (`Some("0")` distinct from `None`).
    pub rating: Option<String>,
    /// FIDE ID when published.
    pub fide_id: Option<String>,
    /// Club or city when published.
    pub club_or_city: Option<String>,
    /// Additional columns aligned with [`StartingListTable::columns`].
    pub values: Vec<Option<String>>,
}

/// Parsed starting rank list (`Starting rank` / `art=0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartingListTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Whether entries are teams or individual players.
    pub kind: EventKind,
    /// Published table heading.
    pub title: Option<String>,
    /// Tournament metadata captured above the header row.
    pub metadata: SheetMetadata,
    /// Preserved secondary/unknown columns.
    pub columns: Vec<StandingsColumn>,
    /// Starting list rows in published order.
    pub rows: Vec<StartingListRow>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One individual board pairing within a team match (`art=3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardPairingRow {
    /// Board number inside the team match (`"1"`, `"2"`, ...).
    pub board: String,
    /// Home-side player title if published.
    pub home_title: Option<String>,
    /// Home-side player name (color decoration stripped).
    pub home_name: String,
    /// Home-side player rating if published.
    pub home_rating: Option<String>,
    /// Home-side color assignment (`white`, `black`, or `unknown`).
    pub home_color: BoardColor,
    /// Away-side player title if published.
    pub away_title: Option<String>,
    /// Away-side player name (color decoration stripped).
    pub away_name: String,
    /// Away-side player rating if published.
    pub away_rating: Option<String>,
    /// Away-side color assignment (`white`, `black`, or `unknown`).
    pub away_color: BoardColor,
    /// Player with White pieces (`None` if missing/bye).
    pub white_name: Option<String>,
    /// Player with Black pieces (`None` if missing/bye).
    pub black_name: Option<String>,
    /// Published board result (for example `"1 - 0"`), or `None` when unplayed.
    pub result: Option<String>,
    /// Explicit status distinguishing played, unplayed, bye, and forfeit games.
    pub status: PairingStatus,
}

/// One team match pairing inside a round (`art=2` and/or `art=3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamPairingRow {
    /// Match number in `art=2`, or fallback team start number in standalone `art=3`.
    pub board: String,
    /// Cleaned home/white team name (decorations like ` *)` and ` (FED)` stripped).
    pub white_team: String,
    /// Original raw published white/home team label.
    pub white_team_raw: String,
    /// White/home team federation when published or parsed from suffix.
    pub white_federation: Option<String>,
    /// White/home team starting number when published.
    pub white_start_no: Option<String>,
    /// Cleaned away/black team name (`"bye"` for byes; inspect `status`).
    pub black_team: String,
    /// Original raw published black/away team label.
    pub black_team_raw: String,
    /// Black/away team federation when published or parsed from suffix.
    pub black_federation: Option<String>,
    /// Black/away team starting number when published.
    pub black_start_no: Option<String>,
    /// White team match points before/after round as published (`None` if absent).
    pub white_mp: Option<String>,
    /// Black team match points as published (`None` if absent).
    pub black_mp: Option<String>,
    /// White team game points as published (`None` if absent).
    pub white_pts: Option<String>,
    /// Black team game points as published (`None` if absent).
    pub black_pts: Option<String>,
    /// Match score string (for example `"2 : 2"`), or `None` when unplayed.
    pub result: Option<String>,
    /// Explicit pairing status (includes `unpaired` and `unknown`).
    pub status: PairingStatus,
    /// Individual board pairings when merged from `art=3` or parsed directly.
    pub boards: Vec<BoardPairingRow>,
}

/// Team matches grouped under one published round heading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRound {
    /// Round number extracted from the heading (`Some("1")`), or `None` when absent.
    pub round: Option<String>,
    /// Heading exactly as published (for example `Round 1 on 2026/09/11 at 15:00`).
    pub label: Option<String>,
    /// Date extracted from the round heading when present (for example `2026/09/11`).
    pub date: Option<String>,
    /// Time extracted from the round heading when present (for example `15:00`).
    pub time: Option<String>,
    /// Team matches in published order.
    pub rows: Vec<TeamPairingRow>,
}

/// Parsed team pairings or board pairings table across one or more rounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingsTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Table heading as published.
    pub title: Option<String>,
    /// Tournament metadata captured above the header row.
    pub metadata: SheetMetadata,
    /// Rounds in published order.
    pub rounds: Vec<PairingRound>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One individual pairing row inside an individual-event pairings sheet (`art=2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndividualPairingRow {
    /// Board number (`"1"`, `"2"`, ...).
    pub board: String,
    /// White player's starting number when published.
    pub white_start_no: Option<String>,
    /// White player's title when published.
    pub white_title: Option<String>,
    /// White player's name.
    pub white_name: String,
    /// White player's federation when published.
    pub white_federation: Option<String>,
    /// White player's rating when published.
    pub white_rating: Option<String>,
    /// White player's points entering/in the round when published.
    pub white_pts: Option<String>,
    /// Black player's starting number when published.
    pub black_start_no: Option<String>,
    /// Black player's title when published.
    pub black_title: Option<String>,
    /// Black player's name (`None` for a bye, unpaired or missing opponent).
    pub black_name: Option<String>,
    /// Original explicit unpaired opponent label (not a participant).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black_raw_label: Option<String>,
    /// Black player's federation when published.
    pub black_federation: Option<String>,
    /// Black player's rating when published.
    pub black_rating: Option<String>,
    /// Black player's points when published.
    pub black_pts: Option<String>,
    /// Published result (for example `"1 - 0"`, `"½ - ½"`), or `None` when unplayed.
    pub result: Option<String>,
    /// Explicit status (includes `unpaired` and `unknown`).
    pub status: PairingStatus,
}

/// Individual pairings grouped under one published round heading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndividualPairingRound {
    /// Round number extracted from heading, or `None` if absent.
    pub round: Option<String>,
    /// Published heading text.
    pub label: Option<String>,
    /// Date extracted from heading when published.
    pub date: Option<String>,
    /// Time extracted from heading when published.
    pub time: Option<String>,
    /// Individual pairings in published order.
    pub rows: Vec<IndividualPairingRow>,
}

/// Parsed individual pairings table (`art=2` for individual events).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndividualPairingsTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Table heading as published.
    pub title: Option<String>,
    /// Tournament metadata captured above the header row.
    pub metadata: SheetMetadata,
    /// Rounds in published order.
    pub rounds: Vec<IndividualPairingRound>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One round's scheduled date/time entry (`art=14` or derived from pairings headings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundScheduleEntry {
    /// Round number if published.
    pub round: Option<String>,
    /// Published round label if present.
    pub label: Option<String>,
    /// Published date string if present.
    pub date: Option<String>,
    /// Published time string if present.
    pub time: Option<String>,
}

/// Parsed or derived tournament round schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundScheduleTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Published heading if present.
    pub title: Option<String>,
    /// Tournament metadata if parsed from a schedule sheet.
    pub metadata: SheetMetadata,
    /// Round schedule entries in published order.
    pub entries: Vec<RoundScheduleEntry>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One round row from a published player info/history sheet (`art=9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerHistoryRow {
    /// Round number as published.
    pub round: String,
    /// Board number when published.
    pub board: Option<String>,
    /// Opponent starting number when published.
    pub opponent_start_no: Option<String>,
    /// Opponent title when published.
    pub opponent_title: Option<String>,
    /// Opponent name (`None` for a bye / not paired round).
    pub opponent_name: Option<String>,
    /// Original explicit unpaired opponent label (not a participant).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent_raw_label: Option<String>,
    /// Opponent rating when published.
    pub opponent_rating: Option<String>,
    /// Opponent federation when published.
    pub opponent_federation: Option<String>,
    /// Opponent points when published.
    pub opponent_pts: Option<String>,
    /// Player's color in this round (`white`, `black`, or `unknown`).
    pub color: BoardColor,
    /// Published result cell, or `None` when unplayed.
    pub result: Option<String>,
    /// Explicit status (includes `unpaired` and `unknown`).
    pub status: PairingStatus,
}

/// Parsed player history / player card sheet (`art=9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerHistoryTable {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Subject player name when published in the sheet header.
    pub player_name: Option<String>,
    /// Table heading as published.
    pub title: Option<String>,
    /// Tournament metadata captured above the table.
    pub metadata: SheetMetadata,
    /// Round-by-round history rows.
    pub rows: Vec<PlayerHistoryRow>,
    /// Non-fatal parse diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// One derived schedule entry for a specific team or player across published rounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleEntry {
    /// Zero-based index of the round in the source pairings table.
    pub round_index: usize,
    /// Round number from the source heading if published.
    pub round: Option<String>,
    /// Published round heading label if present.
    pub round_label: Option<String>,
    /// Published round date if present.
    pub date: Option<String>,
    /// Published round time if present.
    pub time: Option<String>,
    /// Match or board number.
    pub board: String,
    /// Competitor's color (`white`, `black`, or `unknown`).
    pub color: BoardColor,
    /// Opponent team or player name (`None` for a bye).
    pub opponent: Option<String>,
    /// Opponent team name when this entry comes from a team board pairing.
    pub opponent_team: Option<String>,
    /// Competitor's own team name when this entry comes from a team board pairing.
    pub team: Option<String>,
    /// Published result string, or `None` when unplayed.
    pub result: Option<String>,
    /// Explicit status (includes `unpaired` and `unknown`).
    pub status: PairingStatus,
}

/// Derived schedule for one team or player built strictly from published pairings facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompetitorSchedule {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Whether this schedule tracks a team or an individual player.
    pub kind: EventKind,
    /// Competitor name as matched.
    pub name: String,
    /// Ordered schedule entries across rounds where the competitor appeared.
    pub entries: Vec<ScheduleEntry>,
}

/// Diagnostic identifying a team match that could not be matched during board merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnmatchedMatchDiagnostic {
    /// Round number or label where the unmatched match occurred.
    pub round: String,
    /// Normalized white/home team name.
    pub white_team: String,
    /// Normalized black/away team name.
    pub black_team: String,
}

/// Diagnostic identifying an ambiguous team match during board merge (refused, never guessed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmbiguousMatchDiagnostic {
    /// Round number or label where ambiguity was detected.
    pub round: String,
    /// Normalized white/home team name.
    pub white_team: String,
    /// Normalized black/away team name.
    pub black_team: String,
    /// Number of candidate matches found in the board-pairings sheet.
    pub candidate_count: usize,
}

/// Structured report returned by [`crate::merge_pairings_with_boards`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeReport {
    /// Number of team matches unambiguously merged with board pairings.
    pub matched_matches: usize,
    /// Non-bye team matches present in `art=2` that had no matching `art=3` entry.
    pub unmatched_team_matches: Vec<UnmatchedMatchDiagnostic>,
    /// Board-pairing matches present in `art=3` that were not matched to any `art=2` row.
    pub unmatched_board_matches: Vec<UnmatchedMatchDiagnostic>,
    /// Matches skipped because multiple board-pairing candidates matched the same team pair.
    pub ambiguous_matches: Vec<AmbiguousMatchDiagnostic>,
    /// Round identifiers present in `art=2` with no matching round in `art=3`.
    pub unmatched_rounds: Vec<String>,
}

/// Explicit table kind selector for caller-driven parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableKind {
    /// Standings / ranking sheet (`art=0` team or `art=1` individual/team).
    Standings,
    /// Starting rank list (`art=0`).
    StartingList,
    /// Team round pairings (`art=2` team).
    TeamPairings,
    /// Team board-by-board pairings (`art=3`).
    BoardPairings,
    /// Individual round pairings (`art=2` individual).
    IndividualPairings,
    /// Round schedule (`art=14`).
    RoundSchedule,
    /// Player history / player card (`art=9`).
    PlayerHistory,
}

/// Tagged union returned by automatic sheet classification (`parse_xlsx_auto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "table_kind", content = "table", rename_all = "snake_case")]
pub enum ParsedSheet {
    /// Team or individual standings table.
    Standings(StandingsTable),
    /// Starting rank list.
    StartingList(StartingListTable),
    /// Team round pairings (`art=2`).
    TeamPairings(PairingsTable),
    /// Team board pairings (`art=3`).
    BoardPairings(PairingsTable),
    /// Individual round pairings (`art=2`).
    IndividualPairings(IndividualPairingsTable),
    /// Round schedule (`art=14`).
    RoundSchedule(RoundScheduleTable),
    /// Player history / card (`art=9`).
    PlayerHistory(PlayerHistoryTable),
}
