//! **PlyResults** — standalone, pure, bounded Rust parser for official Chess-results
//! tournament spreadsheets (`.xlsx`), with generated WebAssembly/TypeScript bindings.
//!
//! # Architecture
//!
//! - **Pure parsing only:** accepts caller-supplied `&[u8]` or decoded cell grids with
//!   zero network, filesystem, UI, or application-framework dependencies.
//! - **Progressive resource safety:** enforces archive size, entry count, per-entry and
//!   aggregate decompressed bytes, compression ratio, XML nesting/events, and
//!   row/column/cell ceilings before allocation.
//! - **Single semantic core:** native Rust and the generated `plyresults` npm WASM
//!   package share identical DTOs, warnings, and structured error codes.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Structural classification of caller-supplied Chess.com catalogue envelopes.
#[cfg(feature = "room-json")]
pub mod catalogue;
pub mod error;
pub mod limits;
pub mod parser;
pub mod provider;
/// Unofficially supported caller-supplied room inputs within declared scope; no provider transport.
pub mod room;
pub mod time_control;
pub mod tournament;
pub mod types;
pub mod xlsx;

#[cfg(feature = "wasm")]
pub mod wasm;

pub use error::{ErrorCode, PlyResultsError};
pub use limits::ParseLimits;
pub use parser::{
    clean_team_name, derive_player_schedule_from_individual_pairings,
    derive_player_schedule_from_team_pairings, derive_round_schedule_from_pairings,
    derive_team_schedule, merge_pairings_with_boards, parse_board_pairings_sheet,
    parse_individual_pairings_sheet, parse_pairings_sheet, parse_player_history_sheet,
    parse_round_schedule_sheet, parse_sheet_as, parse_sheet_auto, parse_standings_sheet,
    parse_starting_list_sheet,
};
pub use provider::{
    ChessResultsRef, build_chess_results_export_url, classify_export_response,
    is_allowed_chess_results_host, parse_chess_results_url,
};
pub use time_control::{TimeControl, TimeControlStage, normalize_time_control};
pub use tournament::{
    ChessResultsContext, TOURNAMENT_SCHEMA_VERSION, TournamentSnapshot, parse_tournament_xlsx,
};
pub use types::{
    AmbiguousMatchDiagnostic, BoardColor, BoardPairingRow, CompetitorSchedule, EventKind,
    IndividualPairingRound, IndividualPairingRow, IndividualPairingsTable, MergeReport,
    MetadataEntry, PairingRound, PairingStatus, PairingsTable, ParseWarning, ParsedSheet,
    PlayerHistoryRow, PlayerHistoryTable, RoundScheduleEntry, RoundScheduleTable, SCHEMA_VERSION,
    ScheduleEntry, SheetMetadata, StandingRow, StandingsColumn, StandingsTable, StartingListRow,
    StartingListTable, TableKind, TeamPairingRow, UnmatchedMatchDiagnostic,
};
pub use xlsx::{read_xlsx_sheet, read_xlsx_sheet_with_limits};

/// Decode an `.xlsx` buffer with default limits and parse it as a [`StandingsTable`].
pub fn parse_xlsx_standings(bytes: &[u8]) -> Result<StandingsTable, PlyResultsError> {
    parse_xlsx_standings_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a [`StandingsTable`].
pub fn parse_xlsx_standings_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<StandingsTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parser::parse_standings_sheet_owned(rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as a [`StartingListTable`].
pub fn parse_xlsx_starting_list(bytes: &[u8]) -> Result<StartingListTable, PlyResultsError> {
    parse_xlsx_starting_list_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a [`StartingListTable`].
pub fn parse_xlsx_starting_list_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<StartingListTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_starting_list_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as a team [`PairingsTable`] (`art=2`).
pub fn parse_xlsx_team_pairings(bytes: &[u8]) -> Result<PairingsTable, PlyResultsError> {
    parse_xlsx_team_pairings_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a team [`PairingsTable`].
pub fn parse_xlsx_team_pairings_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<PairingsTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_pairings_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as a board [`PairingsTable`] (`art=3`).
pub fn parse_xlsx_board_pairings(bytes: &[u8]) -> Result<PairingsTable, PlyResultsError> {
    parse_xlsx_board_pairings_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a board [`PairingsTable`].
pub fn parse_xlsx_board_pairings_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<PairingsTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_board_pairings_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as an [`IndividualPairingsTable`].
pub fn parse_xlsx_individual_pairings(
    bytes: &[u8],
) -> Result<IndividualPairingsTable, PlyResultsError> {
    parse_xlsx_individual_pairings_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as an [`IndividualPairingsTable`].
pub fn parse_xlsx_individual_pairings_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<IndividualPairingsTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_individual_pairings_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as a [`RoundScheduleTable`].
pub fn parse_xlsx_round_schedule(bytes: &[u8]) -> Result<RoundScheduleTable, PlyResultsError> {
    parse_xlsx_round_schedule_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a [`RoundScheduleTable`].
pub fn parse_xlsx_round_schedule_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<RoundScheduleTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_round_schedule_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as a [`PlayerHistoryTable`].
pub fn parse_xlsx_player_history(bytes: &[u8]) -> Result<PlayerHistoryTable, PlyResultsError> {
    parse_xlsx_player_history_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as a [`PlayerHistoryTable`].
pub fn parse_xlsx_player_history_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<PlayerHistoryTable, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parse_player_history_sheet(&rows)
}

/// Decode an `.xlsx` buffer with default limits and parse it as an explicit [`TableKind`].
pub fn parse_xlsx_as(bytes: &[u8], kind: TableKind) -> Result<ParsedSheet, PlyResultsError> {
    parse_xlsx_as_with_limits(bytes, kind, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and parse it as an explicit [`TableKind`].
pub fn parse_xlsx_as_with_limits(
    bytes: &[u8],
    kind: TableKind,
    limits: &ParseLimits,
) -> Result<ParsedSheet, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    if kind == TableKind::Standings {
        parser::parse_standings_sheet_owned(rows).map(ParsedSheet::Standings)
    } else {
        parse_sheet_as(&rows, kind)
    }
}

/// Decode an `.xlsx` buffer with default limits and auto-classify its table shape.
pub fn parse_xlsx_auto(bytes: &[u8]) -> Result<ParsedSheet, PlyResultsError> {
    parse_xlsx_auto_with_limits(bytes, &ParseLimits::default())
}

/// Decode an `.xlsx` buffer with explicit [`ParseLimits`] and auto-classify its table shape.
pub fn parse_xlsx_auto_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<ParsedSheet, PlyResultsError> {
    let rows = read_xlsx_sheet_with_limits(bytes, limits)?;
    parser::parse_sheet_auto_owned(rows)
}
