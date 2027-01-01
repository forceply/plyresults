//! Optional WebAssembly bindings generated from the single Rust core (`--features wasm`).
//!
//! All functions exchange JSON-serialized DTOs and structured [`PlyResultsError`]
//! objects so that native Rust and JS/TS callers observe identical schemas, field
//! values, warnings, and error codes.

use crate::error::PlyResultsError;
use crate::limits::ParseLimits;
use crate::types::{PairingsTable, TableKind};
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn to_js_err(err: PlyResultsError) -> JsValue {
    let json = serde_json::to_string(&err).unwrap_or_else(|_| {
        r#"{"code":"invalid_input","message":"serialization failed","detail":null}"#.to_string()
    });
    JsValue::from_str(&json)
}

fn to_js_json<T: Serialize>(value: &T) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("failed to serialize output: {e}"),
            "serialize_error",
        ))
    })
}

fn parse_optional_limits(limits_json: Option<String>) -> Result<ParseLimits, JsValue> {
    match limits_json {
        None => Ok(ParseLimits::default()),
        Some(raw) if raw.trim().is_empty() => Ok(ParseLimits::default()),
        Some(raw) => serde_json::from_str::<ParseLimits>(&raw).map_err(|e| {
            to_js_err(PlyResultsError::invalid_input(
                format!("invalid ParseLimits JSON: {e}"),
                "invalid_limits_json",
            ))
        }),
    }
}

fn parse_table_kind(kind: &str) -> Result<TableKind, JsValue> {
    match kind {
        "standings" => Ok(TableKind::Standings),
        "starting_list" => Ok(TableKind::StartingList),
        "team_pairings" => Ok(TableKind::TeamPairings),
        "board_pairings" => Ok(TableKind::BoardPairings),
        "individual_pairings" => Ok(TableKind::IndividualPairings),
        "round_schedule" => Ok(TableKind::RoundSchedule),
        "player_history" => Ok(TableKind::PlayerHistory),
        other => Err(to_js_err(PlyResultsError::invalid_input(
            format!("unknown table kind '{other}'"),
            "invalid_table_kind",
        ))),
    }
}

/// Return the default [`ParseLimits`] serialized as JSON.
#[wasm_bindgen]
pub fn default_parse_limits_json() -> Result<String, JsValue> {
    to_js_json(&ParseLimits::default())
}

/// Decode the first worksheet of an `.xlsx` byte buffer into a JSON 2D string array.
#[wasm_bindgen]
pub fn read_xlsx_sheet_json(bytes: &[u8], limits_json: Option<String>) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let rows = crate::read_xlsx_sheet_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&rows)
}

/// Parse an `.xlsx` standings sheet and return JSON for `StandingsTable`.
#[wasm_bindgen]
pub fn parse_xlsx_standings_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_standings_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` starting list sheet and return JSON for `StartingListTable`.
#[wasm_bindgen]
pub fn parse_xlsx_starting_list_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_starting_list_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` team pairings sheet (`art=2`) and return JSON for `PairingsTable`.
#[wasm_bindgen]
pub fn parse_xlsx_team_pairings_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_team_pairings_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` board pairings sheet (`art=3`) and return JSON for `PairingsTable`.
#[wasm_bindgen]
pub fn parse_xlsx_board_pairings_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_board_pairings_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` individual pairings sheet (`art=2`) and return JSON for `IndividualPairingsTable`.
#[wasm_bindgen]
pub fn parse_xlsx_individual_pairings_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table =
        crate::parse_xlsx_individual_pairings_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` round schedule sheet (`art=14`) and return JSON for `RoundScheduleTable`.
#[wasm_bindgen]
pub fn parse_xlsx_round_schedule_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_round_schedule_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` player history sheet (`art=9`) and return JSON for `PlayerHistoryTable`.
#[wasm_bindgen]
pub fn parse_xlsx_player_history_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let table = crate::parse_xlsx_player_history_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&table)
}

/// Parse an `.xlsx` buffer as an explicit `TableKind` and return JSON for `ParsedSheet`.
#[wasm_bindgen]
pub fn parse_xlsx_as_json(
    bytes: &[u8],
    kind: &str,
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let table_kind = parse_table_kind(kind)?;
    let limits = parse_optional_limits(limits_json)?;
    let parsed = crate::parse_xlsx_as_with_limits(bytes, table_kind, &limits).map_err(to_js_err)?;
    to_js_json(&parsed)
}

/// Auto-detect and parse an `.xlsx` buffer and return JSON for `ParsedSheet`.
#[wasm_bindgen]
pub fn parse_xlsx_auto_json(bytes: &[u8], limits_json: Option<String>) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let parsed = crate::parse_xlsx_auto_with_limits(bytes, &limits).map_err(to_js_err)?;
    to_js_json(&parsed)
}

/// Merge board pairings (`art=3`) into team pairings (`art=2`) and return `{ table, report }` JSON.
#[wasm_bindgen]
pub fn merge_pairings_with_boards_json(
    pairings_json: &str,
    boards_json: &str,
) -> Result<String, JsValue> {
    let mut pairings: PairingsTable = serde_json::from_str(pairings_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid pairings JSON: {e}"),
            "invalid_pairings_json",
        ))
    })?;
    let boards: PairingsTable = serde_json::from_str(boards_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid boards JSON: {e}"),
            "invalid_boards_json",
        ))
    })?;
    let report = crate::merge_pairings_with_boards(&mut pairings, &boards);
    #[derive(Serialize)]
    struct MergedPayload<'a> {
        table: &'a PairingsTable,
        report: &'a crate::MergeReport,
    }
    to_js_json(&MergedPayload {
        table: &pairings,
        report: &report,
    })
}

/// Classify a Chess-results export response body before decoding.
#[wasm_bindgen]
pub fn classify_export_response_wasm(content_type: &str, bytes: &[u8]) -> Result<(), JsValue> {
    crate::classify_export_response(content_type, bytes).map_err(to_js_err)
}

/// Validate and parse a Chess-results tournament URL into a canonical `ChessResultsRef` JSON.
#[wasm_bindgen]
pub fn parse_chess_results_url_json(url: &str) -> Result<String, JsValue> {
    let parsed = crate::parse_chess_results_url(url).map_err(to_js_err)?;
    to_js_json(&parsed)
}

/// Build a canonical Chess-results XLSX export URL from a `ChessResultsRef` JSON.
#[wasm_bindgen]
pub fn build_chess_results_export_url_json(ref_json: &str) -> Result<String, JsValue> {
    let parsed: crate::ChessResultsRef = serde_json::from_str(ref_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid ChessResultsRef JSON: {e}"),
            "invalid_ref_json",
        ))
    })?;
    crate::build_chess_results_export_url(&parsed).map_err(to_js_err)
}

/// Strip arbiter markers and federation suffixes from a team name.
#[wasm_bindgen]
pub fn clean_team_name_wasm(raw: &str) -> String {
    crate::clean_team_name(raw)
}

/// Check whether a host name is an allowlisted Chess-results domain.
#[wasm_bindgen]
pub fn is_allowed_chess_results_host_wasm(host: &str) -> bool {
    crate::is_allowed_chess_results_host(host)
}

/// Derive a round schedule from a JSON-serialized team `PairingsTable`.
#[wasm_bindgen]
pub fn derive_round_schedule_from_pairings_json(pairings_json: &str) -> Result<String, JsValue> {
    let pairings: PairingsTable = serde_json::from_str(pairings_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid pairings JSON: {e}"),
            "invalid_pairings_json",
        ))
    })?;
    let schedule = crate::derive_round_schedule_from_pairings(&pairings);
    to_js_json(&schedule)
}

/// Derive a team's schedule from a JSON-serialized team `PairingsTable`.
#[wasm_bindgen]
pub fn derive_team_schedule_json(pairings_json: &str, team_name: &str) -> Result<String, JsValue> {
    let pairings: PairingsTable = serde_json::from_str(pairings_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid pairings JSON: {e}"),
            "invalid_pairings_json",
        ))
    })?;
    let schedule = crate::derive_team_schedule(&pairings, team_name);
    to_js_json(&schedule)
}

/// Derive a player's schedule from a JSON-serialized team `PairingsTable` (with merged boards).
#[wasm_bindgen]
pub fn derive_player_schedule_from_team_pairings_json(
    pairings_json: &str,
    player_name: &str,
) -> Result<String, JsValue> {
    let pairings: PairingsTable = serde_json::from_str(pairings_json).map_err(|e| {
        to_js_err(PlyResultsError::invalid_input(
            format!("invalid pairings JSON: {e}"),
            "invalid_pairings_json",
        ))
    })?;
    let schedule = crate::derive_player_schedule_from_team_pairings(&pairings, player_name);
    to_js_json(&schedule)
}

/// Derive a player's schedule from a JSON-serialized `IndividualPairingsTable`.
#[wasm_bindgen]
pub fn derive_player_schedule_from_individual_pairings_json(
    pairings_json: &str,
    player_name: &str,
) -> Result<String, JsValue> {
    let pairings: crate::IndividualPairingsTable =
        serde_json::from_str(pairings_json).map_err(|e| {
            to_js_err(PlyResultsError::invalid_input(
                format!("invalid individual pairings JSON: {e}"),
                "invalid_pairings_json",
            ))
        })?;
    let schedule = crate::derive_player_schedule_from_individual_pairings(&pairings, player_name);
    to_js_json(&schedule)
}

/// Return provider admission and exact scope metadata.
#[wasm_bindgen]
pub fn provider_support_json() -> Result<String, JsValue> {
    to_js_json(&crate::tournament::provider_support())
}

/// Normalize a standalone bounded source clock label through the same core.
#[wasm_bindgen]
pub fn normalize_time_control_json(raw: Option<String>, provider: &str) -> Result<String, JsValue> {
    let provider =
        serde_json::from_value(serde_json::Value::String(provider.to_owned())).map_err(|_| {
            to_js_err(PlyResultsError::invalid_input(
                "unknown tournament provider",
                "invalid_tournament_provider",
            ))
        })?;
    to_js_json(&crate::normalize_time_control(raw.as_deref(), provider))
}

/// Return verified/experimental scoped room capabilities without network access.
#[wasm_bindgen]
pub fn chesscom_room_capabilities_json() -> Result<String, JsValue> {
    to_js_json(&crate::tournament::chesscom_room_capabilities())
}

fn parse_snapshot_context(
    context_json: Option<String>,
    limits: &ParseLimits,
) -> Result<crate::tournament::ChessResultsContext, JsValue> {
    match context_json {
        None => Ok(crate::tournament::ChessResultsContext::default()),
        Some(raw) => {
            if raw.len() > limits.max_input_bytes {
                return Err(to_js_err(PlyResultsError::resource_limit(
                    "snapshot context JSON too large",
                    "snapshot_context_limit",
                )));
            }
            serde_json::from_str(&raw).map_err(|_| {
                to_js_err(PlyResultsError::invalid_input(
                    "invalid snapshot context",
                    "snapshot_context_json",
                ))
            })
        }
    }
}
/// Parse the same bounded Chess-results workbook to canonical tournament facts.
#[wasm_bindgen]
pub fn parse_tournament_xlsx_json(
    bytes: &[u8],
    kind: Option<String>,
    context_json: Option<String>,
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let context = parse_snapshot_context(context_json, &limits)?;
    let kind = kind.as_deref().map(parse_table_kind).transpose()?;
    to_js_json(
        &crate::tournament::parse_tournament_xlsx(bytes, kind, &context, &limits)
            .map_err(to_js_err)?,
    )
}
/// Merge two official workbooks through the existing provider merger and canonical projection.
#[wasm_bindgen]
pub fn parse_tournament_team_pairings_with_boards_json(
    team: &[u8],
    boards: &[u8],
    context_json: Option<String>,
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = parse_optional_limits(limits_json)?;
    let context = parse_snapshot_context(context_json, &limits)?;
    to_js_json(
        &crate::tournament::parse_tournament_team_pairings_with_boards(
            team, boards, &context, &limits,
        )
        .map_err(to_js_err)?,
    )
}
/// Opt-in experimental room derivation; no verified live provider integration.
#[wasm_bindgen]
pub fn parse_experimental_chesscom_room_json(
    bytes: &[u8],
    context_json: Option<String>,
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = match limits_json {
        None => crate::room::RoomLimits::default(),
        Some(raw) => serde_json::from_str::<crate::room::RoomLimits>(&raw).map_err(|_| {
            to_js_err(PlyResultsError::invalid_input(
                "invalid room limits",
                "invalid_room_limits",
            ))
        })?,
    };
    let context = match context_json {
        None => crate::tournament::ExperimentalRoomContext::default(),
        Some(raw) => {
            if raw.len() > limits.max_json_bytes {
                return Err(to_js_err(PlyResultsError::resource_limit(
                    "snapshot context JSON too large",
                    "snapshot_context_limit",
                )));
            }
            serde_json::from_str(&raw).map_err(|_| {
                to_js_err(PlyResultsError::invalid_input(
                    "invalid room context",
                    "snapshot_context_json",
                ))
            })?
        }
    };
    to_js_json(
        &crate::tournament::parse_experimental_chesscom_room(bytes, &context, &limits)
            .map_err(to_js_err)?,
    )
}

/// Opt-in partial observation derivation, preserving raw occurrence identities.
#[wasm_bindgen]
pub fn parse_partial_chesscom_room_json(
    bytes: &[u8],
    limits_json: Option<String>,
    identity_scope: Option<String>,
) -> Result<String, JsValue> {
    let limits = match limits_json {
        None => crate::room::RoomLimits::default(),
        Some(raw) => {
            if raw.len() > 1024 {
                return Err(to_js_err(PlyResultsError::invalid_input(
                    "room limits JSON too large",
                    "invalid_room_limits",
                )));
            }
            serde_json::from_str::<crate::room::RoomLimits>(&raw).map_err(|_| {
                to_js_err(PlyResultsError::invalid_input(
                    "invalid room limits",
                    "invalid_room_limits",
                ))
            })?
        }
    };
    let scope = match identity_scope.as_deref() {
        None | Some("room") => crate::room::RoomGameIdentityScope::Room,
        Some("resolved_round") => crate::room::RoomGameIdentityScope::ResolvedRound,
        _ => {
            return Err(to_js_err(PlyResultsError::invalid_input(
                "invalid game identity scope",
                "invalid_game_identity_scope",
            )));
        }
    };
    to_js_json(
        &crate::room::derive_partial_chesscom_room_json_with_scope(bytes, &limits, scope)
            .map_err(to_js_err)?,
    )
}

/// Classify a caller-supplied Chess.com catalogue envelope without transport.
#[wasm_bindgen]
pub fn classify_chesscom_catalogue_json(
    bytes: &[u8],
    limits_json: Option<String>,
) -> Result<String, JsValue> {
    let limits = match limits_json {
        None => crate::catalogue::CatalogueLimits::default(),
        Some(raw) if raw.len() <= 4096 => serde_json::from_str(&raw).map_err(|_| {
            to_js_err(PlyResultsError::invalid_input(
                "invalid catalogue limits",
                "invalid_catalogue_limits",
            ))
        })?,
        Some(_) => {
            return Err(to_js_err(PlyResultsError::invalid_input(
                "catalogue limits JSON too large",
                "invalid_catalogue_limits",
            )));
        }
    };
    to_js_json(
        &crate::catalogue::classify_chesscom_catalogue_json(bytes, &limits).map_err(to_js_err)?,
    )
}
