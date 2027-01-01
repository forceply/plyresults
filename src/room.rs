//! Pure, bounded derivation from a caller-supplied Chess.com event room.
//! A room is an observation, not an authoritative tournament ranking.
use crate::{PlyResultsError, tournament::GameStatus, types::*};
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap},
};

/// Maximum resources for room derivation, in addition to the JSON byte cap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoomLimits {
    /// Maximum input JSON bytes before decoding.
    pub max_json_bytes: usize,
    /// Maximum projected games.
    pub max_games: usize,
    /// Maximum roster entries.
    pub max_players: usize,
    /// Maximum explicit and derived rounds.
    pub max_rounds: usize,
    /// Maximum bytes in each projected text field.
    pub max_field_bytes: usize,
    /// Maximum aggregate projected UTF-8 bytes (typed input as well as JSON).
    pub max_projected_bytes: usize,
}
impl Default for RoomLimits {
    fn default() -> Self {
        Self {
            max_json_bytes: 8 * 1024 * 1024,
            max_games: 25_000,
            max_players: 5_000,
            max_rounds: 1_000,
            max_field_bytes: 4096,
            max_projected_bytes: 32 * 1024 * 1024,
        }
    }
}

fn optional_id<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Text(String),
        Number(u64),
    }
    Ok(Option::<Id>::deserialize(d)?.map(|id| match id {
        Id::Text(s) => s,
        Id::Number(n) => n.to_string(),
    }))
}

fn player_or_default<'de, D: serde::Deserializer<'de>>(d: D) -> Result<ChessComPlayer, D::Error> {
    Ok(Option::<ChessComPlayer>::deserialize(d)?.unwrap_or_default())
}

fn string_or_list<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match Option::<OneOrMany>::deserialize(d)? {
        None => Vec::new(),
        Some(OneOrMany::One(s)) => {
            if s.trim().is_empty() {
                Vec::new()
            } else {
                vec![s]
            }
        }
        Some(OneOrMany::Many(v)) => v.into_iter().filter(|s| !s.trim().is_empty()).collect(),
    })
}

/// Minimal organizer metadata observed on real Chess.com event room games.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChessComGameMetadata {
    /// Organizer-supplied White player label (for example `"bye"`).
    #[serde(skip_serializing_if = "Option::is_none", alias = "source_white_name")]
    pub source_white_name: Option<String>,
    /// Organizer-supplied Black player label (for example `"bye"`).
    #[serde(skip_serializing_if = "Option::is_none", alias = "source_black_name")]
    pub source_black_name: Option<String>,
}

/// Minimal participant details; no account credentials or live-game fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChessComPlayer {
    /// Events API numeric or string player identifier, when published.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none",
        alias = "playerId",
        alias = "player_id"
    )]
    pub id: Option<String>,
    /// Stable provider username, when published.
    pub username: String,
    /// Human display name; never used alone to collapse participants.
    pub name: Option<String>,
    /// FIDE identifier, optionally numeric in JSON.
    #[serde(deserialize_with = "optional_id", alias = "fide_id")]
    pub fide_id: Option<String>,
    /// Published rating, including an explicit zero.
    pub rating: Option<i64>,
    /// Alternative rating field.
    pub elo: Option<i64>,
    /// Alternative classical rating field.
    pub elo_classical: Option<i64>,
    /// Alternative FIDE rating field.
    #[serde(alias = "fide_rating")]
    pub fide_rating: Option<i64>,
    /// Published skill title.
    pub title: Option<String>,
    /// Published federation.
    pub federation: Option<String>,
    /// Alternative federation code.
    #[serde(alias = "country", alias = "federationCode")]
    pub fed: Option<String>,
    /// Published team affiliation.
    #[serde(alias = "teamName", alias = "team_name")]
    pub team: Option<String>,
}

/// One observed board pairing in a room.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChessComRoomGame {
    /// Stable game identifier, when present.
    #[serde(deserialize_with = "optional_id")]
    pub id: Option<String>,
    /// Provider room identifier, cross-checked against the enclosing room.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none",
        alias = "room_id"
    )]
    pub room_id: Option<String>,
    /// Provider round identifier.
    #[serde(deserialize_with = "optional_id", alias = "round_id")]
    pub round_id: Option<String>,
    /// Provider round slug.
    #[serde(alias = "round_slug")]
    pub round_slug: Option<String>,
    /// Published pairing slug, inert metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Published board number, if known.
    pub board: Option<u32>,
    /// Published team match table number.
    pub table: Option<u32>,
    /// Scalar White participant ID reference, cross-checked against `white.id`.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none",
        alias = "white_id"
    )]
    pub white_id: Option<String>,
    /// Scalar Black participant ID reference, cross-checked against `black.id`.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none",
        alias = "black_id"
    )]
    pub black_id: Option<String>,
    /// Participant with White pieces.
    #[serde(deserialize_with = "player_or_default")]
    pub white: ChessComPlayer,
    /// Participant with Black pieces.
    #[serde(deserialize_with = "player_or_default")]
    pub black: ChessComPlayer,
    /// Published alternative White rating.
    #[serde(alias = "white_elo")]
    pub white_elo: Option<i64>,
    /// Published alternative Black rating.
    #[serde(alias = "black_elo")]
    pub black_elo: Option<i64>,
    /// Published alternative White title.
    #[serde(skip_serializing_if = "Option::is_none", alias = "white_title")]
    pub white_title: Option<String>,
    /// Published alternative Black title.
    #[serde(skip_serializing_if = "Option::is_none", alias = "black_title")]
    pub black_title: Option<String>,
    /// Published White team when present (may hold federation codes in individual events).
    #[serde(alias = "white_team", alias = "whiteTeamName")]
    pub white_team: Option<String>,
    /// Published Black team when present (may hold federation codes in individual events).
    #[serde(alias = "black_team", alias = "blackTeamName")]
    pub black_team: Option<String>,
    /// Published result string (unknown values are not scored).
    pub result: Option<String>,
    /// Explicit provider pairing state, if present (e.g. bye/forfeit/ongoing).
    pub status: Option<String>,
    /// Explicit provider termination label, if present (e.g. `"forfeit"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub termination: Option<String>,
    /// Minimal organizer metadata such as source player labels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ChessComGameMetadata>,
}

/// Published round metadata. Missing completion is not a final match result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChessComRound {
    /// Published stable identifier.
    #[serde(deserialize_with = "optional_id")]
    pub id: Option<String>,
    /// Published room identifier, cross-checked against the enclosing room.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none",
        alias = "room_id"
    )]
    pub room_id: Option<String>,
    /// Published slug.
    pub slug: Option<String>,
    /// Published round name.
    pub name: Option<String>,
    /// Published scheduled start, preserved verbatim.
    #[serde(alias = "start_at")]
    pub start_at: Option<String>,
    /// Published scheduled end, preserved verbatim.
    #[serde(alias = "end_at")]
    pub end_at: Option<String>,
    /// Explicit published round number when known.
    #[serde(alias = "number", alias = "round_number")]
    pub round_number: Option<u32>,
    /// Explicit completed-round marker.
    pub finished: Option<bool>,
}

/// Minimal reusable projection of a room JSON, without transport or live moves.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChessComRoom {
    /// Room identifier from the Events API.
    #[serde(
        deserialize_with = "optional_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub id: Option<String>,
    /// Room slug from the Events API.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// Room display name.
    pub name: String,
    /// Tournament/event display name.
    #[serde(alias = "event_name")]
    pub event_name: Option<String>,
    /// Parent index display name (generic placeholders like `"MainIndex"` are ignored in titles).
    #[serde(skip_serializing_if = "Option::is_none", alias = "index_name")]
    pub index_name: Option<String>,
    /// Explicit event type, if published.
    #[serde(alias = "event_type")]
    pub event_type: Option<String>,
    /// Format label, if published.
    pub format: Option<String>,
    /// Source state label, if published.
    pub status: Option<String>,
    /// Provider-published scoring (`win-draw-loss` for team matches, or `win-draw` for games).
    pub scoring: Option<String>,
    /// Published tiebreak codes (for example `["bhc1", "bh", "aroc1", "de"]`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tiebreaks: Vec<String>,
    /// Newline-separated Events API player IDs recording tiebreak order overrides.
    #[serde(skip_serializing_if = "Option::is_none", alias = "tiebreaks_override")]
    pub tiebreaks_override: Option<String>,
    /// Optional explicit expected board count per team match.
    pub expected_boards: Option<u32>,
    /// Explicit assertion that the supplied room covers its entire event scope.
    pub complete: Option<bool>,
    /// Published time control.
    #[serde(alias = "time_control", alias = "tc")]
    pub time_control: Option<String>,
    /// Alternative time-control label.
    pub time_controls: Option<String>,
    /// Published venue.
    pub venue: Option<String>,
    /// Alternative location label.
    pub location: Option<String>,
    /// Published official site URL as inert metadata, not fetched.
    pub website: Option<String>,
    /// Alternative official URL field from Chess.com Events API (`http://dummy.url` ignored).
    #[serde(skip_serializing_if = "Option::is_none", alias = "official_url")]
    pub official_url: Option<String>,
    /// Linked official Chess-results URLs as inert metadata, never fetched.
    #[serde(
        deserialize_with = "string_or_list",
        skip_serializing_if = "Vec::is_empty",
        alias = "chess_results_urls"
    )]
    pub chess_results_urls: Vec<String>,
    /// Published FIDE-rated indicator.
    #[serde(alias = "fide_rated", alias = "isFideRated")]
    pub fide_rated: Option<bool>,
    /// Published start in epoch seconds/milliseconds.
    #[serde(alias = "start_time")]
    pub start_time: Option<i64>,
    /// Alternative numeric start field.
    #[serde(alias = "start_date")]
    pub start_date: Option<i64>,
    /// Published end in epoch seconds/milliseconds.
    #[serde(alias = "end_time")]
    pub end_time: Option<i64>,
    /// Alternative numeric end field.
    #[serde(alias = "end_date")]
    pub end_date: Option<i64>,
    /// Published start string, preserved when present.
    pub start_at: Option<String>,
    /// Published end string, preserved when present.
    pub end_at: Option<String>,
    /// Observed player roster.
    pub players: Vec<ChessComPlayer>,
    /// Observed rounds.
    pub rounds: Vec<ChessComRound>,
    /// Observed games.
    pub games: Vec<ChessComRoomGame>,
}

/// Explicit caller evidence for the scope of a game identifier. Do not
/// infer round-local identity from conflicting observations alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomGameIdentityScope {
    /// Default: a game ID identifies one game in the supplied room.
    #[default]
    Room,
    /// Caller warrants IDs are round-local; distinct uniquely resolved
    /// declared rounds may share a game ID.
    ResolvedRound,
}

/// Explicit observed source scope and ranking assumptions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomDerivationInfo {
    /// Always `false`: derived room standings are not official standings.
    pub authoritative: bool,
    /// Whether the caller supplied explicit complete scope.
    pub complete_scope: bool,
    /// Ranking rules used by this derivation, not claimed official.
    pub ranking_basis: String,
    /// Explicit or assumed calculation of match points.
    pub scoring_basis: String,
    /// Provider format, if supplied.
    pub format: Option<String>,
    /// Optional website metadata, never fetched.
    pub website: Option<String>,
    /// FIDE-rated indication, if supplied.
    pub fide_rated: Option<bool>,
    /// Normalized numeric or ISO start timestamp in epoch milliseconds.
    pub start_ms: Option<i64>,
    /// Normalized numeric or ISO end timestamp in epoch milliseconds.
    pub end_ms: Option<i64>,
}

/// Either individual or team pairing output, using the shared table schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "table", rename_all = "snake_case")]
pub enum RoomPairings {
    /// Individual board pairings.
    Individual(IndividualPairingsTable),
    /// Team matches with board-level pairings.
    Team(PairingsTable),
}

/// Lean room-derived tables for consumers that need only standings and pairings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedRoomCore {
    /// Shared schema version.
    pub schema_version: u32,
    /// Non-authoritative source provenance and scoring metadata.
    pub derivation: RoomDerivationInfo,
    /// Computed standings.
    pub standings: StandingsTable,
    /// Observed pairings.
    pub pairings: RoomPairings,
    /// Non-fatal source diagnostics.
    pub warnings: Vec<ParseWarning>,
}
/// Room-derived presentation: computed values and provisional ordering only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedRoomTables {
    /// Shared schema version.
    pub schema_version: u32,
    /// Derivation provenance and scoring metadata.
    pub derivation: RoomDerivationInfo,
    /// Computed standings (ranks are explicitly provisional).
    pub standings: StandingsTable,
    /// Observed participant list ordered by rating (not official seeds).
    pub starting_list: StartingListTable,
    /// Pairings with published results and statuses.
    pub pairings: RoomPairings,
    /// Published/derived round schedule.
    pub schedule: RoundScheduleTable,
    /// Non-fatal diagnostics explaining source limitations.
    pub warnings: Vec<ParseWarning>,
}

fn nonempty(s: Option<&str>) -> Option<String> {
    s.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
fn key(s: &str) -> String {
    s.trim().to_lowercase()
}
fn warn(w: &mut Vec<ParseWarning>, code: &str, message: &str) {
    if !w.iter().any(|item| item.code == code) {
        w.push(ParseWarning {
            code: code.into(),
            message: message.into(),
        });
    }
}
fn limit_error() -> PlyResultsError {
    PlyResultsError::resource_limit("room projection exceeds configured limits", "room_limit")
}
fn invalid(detail: &str) -> PlyResultsError {
    PlyResultsError::invalid_input("invalid or ambiguous room projection", detail)
}
pub(crate) fn rating(p: &ChessComPlayer) -> Option<String> {
    p.rating
        .or(p.elo)
        .or(p.elo_classical)
        .or(p.fide_rating)
        .filter(|n| *n >= 0)
        .map(|n| n.to_string())
}
fn display(p: &ChessComPlayer) -> String {
    nonempty(p.name.as_deref())
        .or_else(|| nonempty(Some(&p.username)))
        .or_else(|| nonempty(p.id.as_deref()))
        .or_else(|| nonempty(p.fide_id.as_deref()))
        .unwrap_or_default()
}
pub(crate) fn is_explicit_bye_player(p: &ChessComPlayer, source_label: Option<&str>) -> bool {
    if trimmed(Some(&p.username)).is_some()
        || valid_fide(p.fide_id.as_deref()).is_some()
        || trimmed(p.federation.as_deref()).is_some()
        || trimmed(p.fed.as_deref()).is_some()
        || trimmed(p.title.as_deref()).is_some()
    {
        return false;
    }
    trimmed(p.name.as_deref()).is_some_and(|n| folded(n) == "bye")
        || trimmed(source_label).is_some_and(|n| folded(n) == "bye")
}
fn clean_website(url: Option<&str>) -> Option<String> {
    let u = nonempty(url)?;
    let lower = u.trim_end_matches('/').to_ascii_lowercase();
    if matches!(lower.as_str(), "http://dummy.url" | "https://dummy.url") {
        None
    } else {
        Some(u)
    }
}
fn timestamp(n: Option<i64>, iso: Option<&str>) -> Option<i64> {
    n.filter(|n| *n >= 0)
        .and_then(|n| {
            if n < 1_000_000_000_000 {
                n.checked_mul(1000)
            } else {
                Some(n)
            }
        })
        .or_else(|| {
            iso.and_then(|s| {
                chrono::DateTime::parse_from_rfc3339(s)
                    .ok()
                    .map(|t| t.timestamp_millis())
            })
        })
}
fn points(q: u64) -> String {
    // exact quarter units, including SB quarters
    let n = q / 4;
    match q % 4 {
        0 => n.to_string(),
        1 => format!("{n}.25"),
        2 => {
            if n == 0 {
                "½".into()
            } else {
                format!("{n}½")
            }
        }
        _ => format!("{n}.75"),
    }
}
pub(crate) fn unfinished_status(status: Option<&str>) -> Option<GameStatus> {
    let s = folded(status.unwrap_or(""));
    match s.as_ref() {
        "ongoing" | "live" | "in_progress" | "in-progress" | "inprogress" | "playing"
        | "active" | "started" => Some(GameStatus::Live),
        "cancelled" | "canceled" | "aborted" => Some(GameStatus::Cancelled),
        "postponed" => Some(GameStatus::Postponed),
        "withdrawn" => Some(GameStatus::Withdrawn),
        "unplayed" | "scheduled" | "pending" | "not_started" | "not-started" | "notstarted"
        | "upcoming" | "adjourned" | "suspended" | "paused" => Some(GameStatus::Unplayed),
        _ => None,
    }
}
fn known_completed_status(status: &str) -> bool {
    // Explicit terminal lifecycle words are not scores by themselves.
    matches!(
        status,
        "played"
            | "finished"
            | "complete"
            | "completed"
            | "ended"
            | "final"
            | "forfeit"
            | "double-forfeit"
            | "double_forfeit"
            | "bye"
            | "awarded"
    )
}
fn explicitly_aborted(status: &str, termination: &str) -> bool {
    status == "aborted" || termination == "aborted"
}
pub(crate) fn canonical_unplayed_status(g: &ChessComRoomGame) -> Option<GameStatus> {
    let status = folded(g.status.as_deref().unwrap_or(""));
    let termination = folded(g.termination.as_deref().unwrap_or(""));
    if explicitly_aborted(status.as_ref(), termination.as_ref()) {
        return Some(GameStatus::Cancelled);
    }
    unfinished_status(g.status.as_deref()).or_else(|| {
        (!status.is_empty() && !known_completed_status(status.as_ref()))
            .then_some(GameStatus::Unknown)
    })
}
pub(crate) fn has_stable_room_identity(p: &ChessComPlayer, scalar: Option<&str>) -> bool {
    trimmed(Some(&p.username)).is_some()
        || valid_fide(p.fide_id.as_deref()).is_some()
        || trimmed(p.id.as_deref())
            .or_else(|| trimmed(scalar))
            .is_some()
}
pub(crate) fn absent_bye_side(
    p: &ChessComPlayer,
    scalar: Option<&str>,
    explicit_bye: bool,
) -> bool {
    explicit_bye || (!has_stable_room_identity(p, scalar) && trimmed(p.name.as_deref()).is_none())
}
fn parse_bye_score(norm: &str) -> Option<(u64, u64)> {
    match norm {
        "1-0" => Some((4, 0)),
        "0-1" => Some((0, 4)),
        "½-½" | "1/2-1/2" | "0.5-0.5" => Some((2, 2)),
        "1/2-0" | "0.5-0" | "½-0" => Some((2, 0)),
        "0-1/2" | "0-0.5" | "0-½" => Some((0, 2)),
        "0-0" => Some((0, 0)),
        _ => None,
    }
}
fn game_bye_sides(g: &ChessComRoomGame) -> (bool, bool) {
    let meta = g.metadata.as_ref();
    (
        is_explicit_bye_player(&g.white, meta.and_then(|m| m.source_white_name.as_deref())),
        is_explicit_bye_player(&g.black, meta.and_then(|m| m.source_black_name.as_deref())),
    )
}
pub(crate) fn result_status(
    g: &ChessComRoomGame,
    w: &mut Vec<ParseWarning>,
) -> (PairingStatus, Option<(u64, u64)>) {
    let (white_bye, black_bye) = game_bye_sides(g);
    result_status_with_byes(g, w, white_bye, black_bye)
}
fn result_status_with_byes(
    g: &ChessComRoomGame,
    w: &mut Vec<ParseWarning>,
    white_bye: bool,
    black_bye: bool,
) -> (PairingStatus, Option<(u64, u64)>) {
    let raw = g.result.as_deref().unwrap_or("").trim();
    // Common recorded game has no explicit lifecycle override or bye.
    // The exact conventional result tokens need no lexical normalization.
    if g.status.is_none() && g.termination.is_none() && !white_bye && !black_bye {
        match raw {
            "1-0" => return (PairingStatus::Played, Some((4, 0))),
            "0-1" => return (PairingStatus::Played, Some((0, 4))),
            "½-½" | "1/2-1/2" | "0.5-0.5" => return (PairingStatus::Played, Some((2, 2))),
            "*" | "" => return (PairingStatus::Unplayed, None),
            _ => {}
        }
    }
    let norm: Cow<'_, str> = match raw {
        "1-0" | "0-1" | "½-½" | "1/2-1/2" | "0.5-0.5" | "1/2-0" | "0-1/2" | "0.5-0" | "0-0.5"
        | "0-0" | "*" | "" | "bye" | "+--" | "--+" | "1f-0f" | "0f-1f" => Cow::Borrowed(raw),
        _ => Cow::Owned(
            raw.to_ascii_lowercase()
                .replace('½', "1/2")
                .replace(':', "-")
                .replace(',', ".")
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect(),
        ),
    };
    let status = folded(g.status.as_deref().unwrap_or(""));
    let term = folded(g.termination.as_deref().unwrap_or(""));
    // Aborted games never award points, including contradictory bye markers or
    // final-looking tokens. A conventional aborted 0-0 is not a double forfeit.
    if explicitly_aborted(status.as_ref(), term.as_ref()) {
        let conflicting_result = !norm.is_empty() && norm != "*" && norm != "0-0";
        let conflicting_lifecycle = (!status.is_empty()
            && !matches!(
                status.as_ref(),
                "aborted" | "cancelled" | "canceled" | "unplayed"
            ))
            || (status == "aborted" && !term.is_empty() && term != "aborted");
        if conflicting_result || conflicting_lifecycle || white_bye || black_bye {
            warn(
                w,
                "conflicting_result_status",
                "Aborted game conflicts with a result, lifecycle or bye marker; score withheld.",
            );
        }
        return (PairingStatus::Unplayed, None);
    }
    // Explicit unfinished states MUST take precedence over any result token,
    // forfeit marker, or bye heuristic so ongoing/unplayed games are never
    // counted as completed.
    if unfinished_status(g.status.as_deref()).is_some() {
        if !raw.is_empty() && raw != "*" {
            warn(
                w,
                "conflicting_result_status",
                "Explicit unfinished status conflicts with a result; score withheld.",
            );
        }
        return (PairingStatus::Unplayed, None);
    }
    // Unlike free-text termination descriptions, an explicit unrecognized
    // lifecycle is not evidence that a game finished. Preserve the caller's
    // raw observation, diagnose it and fail closed rather than award points.
    if !status.is_empty() && !known_completed_status(status.as_ref()) {
        warn(
            w,
            "unknown_game_status",
            "Unrecognized explicit game lifecycle; score withheld.",
        );
        return (PairingStatus::Unplayed, None);
    }
    // An explicit double-forfeit cannot become a positive bye award.
    if matches!(term.as_ref(), "double-forfeit" | "double_forfeit")
        || matches!(status.as_ref(), "double-forfeit" | "double_forfeit")
    {
        if status == "bye" || norm == "bye" || white_bye || black_bye {
            warn(
                w,
                "conflicting_result_status",
                "Double-forfeit conflicts with a bye marker; no positive score awarded.",
            );
        }
        let p = match norm.as_ref() {
            "0-0" | "0f-0f" | "" | "*" => Some((0, 0)),
            _ => None,
        };
        if p.is_none() {
            warn(
                w,
                "unknown_forfeit_score",
                "Double-forfeit conflicts with the published result; score withheld.",
            );
        }
        return (PairingStatus::Forfeit, p);
    }
    if status == "bye" || norm == "bye" || white_bye || black_bye {
        let real_white = !white_bye && has_stable_room_identity(&g.white, g.white_id.as_deref());
        let real_black = !black_bye && has_stable_room_identity(&g.black, g.black_id.as_deref());
        let score = parse_bye_score(norm.as_ref());
        if score.is_some() && real_white == real_black {
            warn(
                w,
                "ambiguous_bye_score",
                "Scored bye without exactly one identified participant; score withheld.",
            );
        } else if score.is_none() && !norm.is_empty() && norm != "*" && norm != "bye" {
            warn(
                w,
                "unknown_result",
                "An unrecognized result is preserved but not scored.",
            );
        }
        return (
            PairingStatus::Bye,
            if real_white != real_black {
                score
            } else {
                None
            },
        );
    }
    if status == "awarded" {
        let points = match norm.as_ref() {
            "1-0" => Some((4, 0)),
            "0-1" => Some((0, 4)),
            "½-½" | "1/2-1/2" | "0.5-0.5" => Some((2, 2)),
            "0-0" => Some((0, 0)),
            _ => None,
        };
        if points.is_none() && !norm.is_empty() && norm != "*" {
            warn(
                w,
                "unknown_result",
                "An unrecognized awarded result is preserved but not scored.",
            );
        }
        return (PairingStatus::Awarded, points);
    }
    // A recorded decisive/default result with termination Unplayed is a
    // non-played award, not a played win (independent official corroboration).
    // Never infer scoring from an empty or ambiguous termination/result.
    if term == "unplayed" && matches!(norm.as_ref(), "½-½" | "1/2-1/2" | "0.5-0.5") {
        return (PairingStatus::Awarded, Some((2, 2)));
    }
    if term == "unplayed"
        && !matches!(
            norm.as_ref(),
            "1-0" | "0-1" | "+--" | "--+" | "1f-0f" | "0f-1f" | "1-0f" | "0-1f" | "0f-0f" | "0-0"
        )
    {
        if !norm.is_empty() && norm != "*" {
            warn(
                w,
                "conflicting_result_status",
                "Unplayed termination with ambiguous score; score withheld.",
            );
        }
        return (PairingStatus::Unplayed, None);
    }
    // Real provider rooms sometimes attach termination="forfeit" to drawn
    // results (e.g. arbiter-adjudicated/overridden draws). Preserve the half
    // point for each side as an awarded non-played result.
    if (status == "forfeit" || term == "forfeit")
        && matches!(norm.as_ref(), "½-½" | "1/2-1/2" | "0.5-0.5")
    {
        return (PairingStatus::Awarded, Some((2, 2)));
    }
    if status == "forfeit"
        || term == "forfeit"
        || term == "unplayed"
        || matches!(
            norm.as_ref(),
            "+--" | "--+" | "1f-0f" | "0f-1f" | "1-0f" | "0-1f" | "0f-0f" | "0-0"
        )
    {
        let p = match norm.as_ref() {
            "+--" | "1f-0f" | "1-0f" | "1-0" => Some((4, 0)),
            "--+" | "0f-1f" | "0-1f" | "0-1" => Some((0, 4)),
            "0f-0f" | "0-0" => Some((0, 0)),
            _ => None,
        };
        if p.is_none() {
            warn(
                w,
                "unknown_forfeit_score",
                "Forfeit without a recognized published score is not scored.",
            );
        }
        return (PairingStatus::Forfeit, p);
    }
    let p = match norm.as_ref() {
        "1-0" => Some((4, 0)),
        "0-1" => Some((0, 4)),
        "½-½" | "1/2-1/2" | "0.5-0.5" => Some((2, 2)),
        _ => None,
    };
    if p.is_some() {
        (PairingStatus::Played, p)
    } else {
        if !norm.is_empty() && norm != "*" {
            warn(
                w,
                "unknown_result",
                "An unrecognized result is preserved but not scored.",
            );
        }
        (PairingStatus::Unplayed, None)
    }
}
fn validate(r: &ChessComRoom, l: &RoomLimits) -> Result<(), PlyResultsError> {
    validate_with_mode(r, l, true)
}
fn validate_with_mode(
    r: &ChessComRoom,
    l: &RoomLimits,
    strict_game_side_ids: bool,
) -> Result<(), PlyResultsError> {
    if [
        l.max_json_bytes,
        l.max_games,
        l.max_players,
        l.max_rounds,
        l.max_field_bytes,
        l.max_projected_bytes,
    ]
    .contains(&0)
    {
        return Err(invalid("invalid_room_limits"));
    }
    if r.games.len() > l.max_games
        || r.players.len() > l.max_players
        || r.rounds.len() > l.max_rounds
    {
        return Err(limit_error());
    }
    let total = std::cell::Cell::new(0usize);
    let check = |v: Option<&str>| {
        let Some(v) = v else {
            return Ok(());
        };
        let len = v.len();
        let next = total.get().saturating_add(len);
        if len > l.max_field_bytes || next > l.max_projected_bytes {
            Err(limit_error())
        } else {
            total.set(next);
            Ok(())
        }
    };
    for v in [
        r.id.as_deref(),
        r.slug.as_deref(),
        Some(r.name.as_str()),
        r.event_name.as_deref(),
        r.index_name.as_deref(),
        r.event_type.as_deref(),
        r.format.as_deref(),
        r.status.as_deref(),
        r.scoring.as_deref(),
        r.time_control.as_deref(),
        r.time_controls.as_deref(),
        r.venue.as_deref(),
        r.location.as_deref(),
        r.website.as_deref(),
        r.official_url.as_deref(),
        r.start_at.as_deref(),
        r.end_at.as_deref(),
    ] {
        check(v)?;
    }
    if let Some(tbo) = r.tiebreaks_override.as_deref() {
        let next = total.get().saturating_add(tbo.len());
        if next > l.max_projected_bytes {
            return Err(limit_error());
        }
        total.set(next);
    }
    for tb in &r.tiebreaks {
        check(Some(tb.as_str()))?;
    }
    for u in &r.chess_results_urls {
        check(Some(u.as_str()))?;
    }
    let room_id = trimmed(r.id.as_deref());
    let player = |p: &ChessComPlayer| -> Result<(), PlyResultsError> {
        for v in [
            p.id.as_deref(),
            Some(p.username.as_str()),
            p.name.as_deref(),
            p.fide_id.as_deref(),
            p.title.as_deref(),
            p.federation.as_deref(),
            p.fed.as_deref(),
            p.team.as_deref(),
        ] {
            check(v)?;
        }
        Ok(())
    };
    for p in &r.players {
        player(p)?;
    }
    for g in &r.games {
        if let (Some(expected), Some(actual)) = (room_id, trimmed(g.room_id.as_deref()))
            && expected != actual
        {
            return Err(invalid("conflicting_room_id"));
        }
        if strict_game_side_ids {
            if let (Some(ref_id), Some(nested_id)) = (
                trimmed(g.white_id.as_deref()),
                trimmed(g.white.id.as_deref()),
            ) && ref_id != nested_id
            {
                return Err(invalid("conflicting_player_identity"));
            }
            if let (Some(ref_id), Some(nested_id)) = (
                trimmed(g.black_id.as_deref()),
                trimmed(g.black.id.as_deref()),
            ) && ref_id != nested_id
            {
                return Err(invalid("conflicting_player_identity"));
            }
        }
        player(&g.white)?;
        player(&g.black)?;
        for v in [
            g.id.as_deref(),
            g.room_id.as_deref(),
            g.round_id.as_deref(),
            g.round_slug.as_deref(),
            g.slug.as_deref(),
            g.white_id.as_deref(),
            g.black_id.as_deref(),
            g.white_title.as_deref(),
            g.black_title.as_deref(),
            g.white_team.as_deref(),
            g.black_team.as_deref(),
            g.result.as_deref(),
            g.status.as_deref(),
            g.termination.as_deref(),
            g.metadata
                .as_ref()
                .and_then(|m| m.source_white_name.as_deref()),
            g.metadata
                .as_ref()
                .and_then(|m| m.source_black_name.as_deref()),
        ] {
            check(v)?;
        }
    }
    for round in &r.rounds {
        if let (Some(expected), Some(actual)) = (room_id, trimmed(round.room_id.as_deref()))
            && expected != actual
        {
            return Err(invalid("conflicting_room_id"));
        }
        for v in [
            round.id.as_deref(),
            round.room_id.as_deref(),
            round.slug.as_deref(),
            round.name.as_deref(),
            round.start_at.as_deref(),
            round.end_at.as_deref(),
        ] {
            check(v)?;
        }
    }
    Ok(())
}

/// Ensure an owned observation can round-trip through JavaScript without
/// narrowing integer facts. Used by canonical and partial wire models.
pub(crate) fn validate_js_numeric(room: &ChessComRoom) -> Result<(), PlyResultsError> {
    const MAX_SAFE: u64 = 9_007_199_254_740_991;
    let safe = |n: Option<i64>| n.is_none_or(|n| n.unsigned_abs() <= MAX_SAFE);
    let safe_player = |p: &crate::room::ChessComPlayer| {
        [p.rating, p.elo, p.elo_classical, p.fide_rating]
            .into_iter()
            .all(safe)
    };
    if ![
        room.start_time,
        room.start_date,
        room.end_time,
        room.end_date,
    ]
    .into_iter()
    .all(safe)
        || !room.players.iter().all(safe_player)
        || !room.games.iter().all(|g| {
            safe_player(&g.white) && safe_player(&g.black) && safe(g.white_elo) && safe(g.black_elo)
        })
    {
        return Err(PlyResultsError::invalid_input(
            "room numeric field exceeds exactly representable JS integer range",
            "snapshot_numeric_range",
        ));
    }
    Ok(())
}

fn trimmed(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|v| !v.is_empty())
}
fn valid_fide(s: Option<&str>) -> Option<&str> {
    let s = trimmed(s)?;
    if s.bytes().all(|c| c.is_ascii_digit()) && s.bytes().any(|c| c != b'0') {
        let stripped = s.trim_start_matches('0');
        Some(if stripped.is_empty() { s } else { stripped })
    } else {
        None
    }
}
fn folded(s: &str) -> Cow<'_, str> {
    let s = s.trim();
    if s.bytes().all(|c| c.is_ascii() && !c.is_ascii_uppercase()) {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(s.to_lowercase())
    }
}
#[derive(Debug, Default)]
struct IdentityIndex {
    users: HashMap<String, usize>,
    fides: HashMap<String, usize>,
    provider_ids: HashMap<String, usize>,
    players: Vec<ChessComPlayer>,
}
impl IdentityIndex {
    fn create(r: &ChessComRoom, max_players: usize) -> Result<Self, PlyResultsError> {
        let observations =
            r.players
                .iter()
                .map(|p| (p, None, None, None))
                .chain(r.games.iter().flat_map(|g| {
                    let meta = g.metadata.as_ref();
                    [
                        (
                            &g.white,
                            meta.and_then(|m| m.source_white_name.as_deref()),
                            g.white_id.as_deref(),
                            g.white_title.as_deref(),
                        ),
                        (
                            &g.black,
                            meta.and_then(|m| m.source_black_name.as_deref()),
                            g.black_id.as_deref(),
                            g.black_title.as_deref(),
                        ),
                    ]
                }));
        let mut user_to_fide: HashMap<Cow<'_, str>, &str> = HashMap::new();
        let mut fide_to_user: HashMap<&str, Cow<'_, str>> = HashMap::new();
        let mut user_to_pid: HashMap<Cow<'_, str>, &str> = HashMap::new();
        let mut pid_to_user: HashMap<&str, Cow<'_, str>> = HashMap::new();
        let mut pid_to_fide: HashMap<&str, &str> = HashMap::new();
        let mut fide_to_pid: HashMap<&str, &str> = HashMap::new();
        let has_other_namespace = |p: &ChessComPlayer| p.id.is_some() || p.fide_id.is_some();
        let has_other_namespace = r.players.iter().any(has_other_namespace)
            || r.games.iter().any(|g| {
                g.white_id.is_some()
                    || g.black_id.is_some()
                    || has_other_namespace(&g.white)
                    || has_other_namespace(&g.black)
            });
        if has_other_namespace {
            for (p, source_label, scalar_id, _) in observations.clone() {
                if is_explicit_bye_player(p, source_label) {
                    continue;
                }
                let pid = trimmed(p.id.as_deref()).or_else(|| trimmed(scalar_id));
                let fide = valid_fide(p.fide_id.as_deref());
                let user = trimmed(Some(&p.username)).map(folded);
                if let (Some(f), Some(u)) = (fide, user.as_ref())
                    && (user_to_fide
                        .insert(u.clone(), f)
                        .is_some_and(|old| old != f)
                        || fide_to_user
                            .insert(f, u.clone())
                            .is_some_and(|old| old != *u))
                {
                    return Err(invalid("conflicting_player_identity"));
                }
                if let (Some(id), Some(u)) = (pid, user.as_ref())
                    && (user_to_pid
                        .insert(u.clone(), id)
                        .is_some_and(|old| old != id)
                        || pid_to_user
                            .insert(id, u.clone())
                            .is_some_and(|old| old != *u))
                {
                    return Err(invalid("conflicting_player_identity"));
                }
                if let (Some(f), Some(id)) = (fide, pid)
                    && (pid_to_fide.insert(id, f).is_some_and(|old| old != f)
                        || fide_to_pid.insert(f, id).is_some_and(|old| old != id))
                {
                    return Err(invalid("conflicting_player_identity"));
                }
            }
        }
        let expected = r.players.len().min(max_players);
        let mut this = Self {
            users: HashMap::with_capacity(expected),
            fides: HashMap::with_capacity(if has_other_namespace { expected } else { 0 }),
            provider_ids: HashMap::with_capacity(if has_other_namespace { expected } else { 0 }),
            players: Vec::with_capacity(expected),
        };
        for (p, source_label, scalar_id, game_title) in observations {
            if is_explicit_bye_player(p, source_label) {
                continue;
            }
            let user = trimmed(Some(&p.username)).map(folded);
            // A complete, prior scan has established whether any current
            // observation can carry a non-username identity. In username-only
            // rooms there are no linked claims to construct or validate.
            let (pid, fide) = if has_other_namespace {
                let pid = trimmed(p.id.as_deref())
                    .or_else(|| trimmed(scalar_id))
                    .or_else(|| user.as_ref().and_then(|u| user_to_pid.get(u).copied()));
                let fide = valid_fide(p.fide_id.as_deref())
                    .or_else(|| user.as_ref().and_then(|u| user_to_fide.get(u).copied()))
                    .or_else(|| pid.and_then(|id| pid_to_fide.get(id).copied()));
                (pid, fide)
            } else {
                (None, None)
            };
            if user.is_none() && fide.is_none() && pid.is_none() {
                continue;
            }
            let u_id = user
                .as_ref()
                .and_then(|u| this.users.get(u.as_ref()).copied());
            let f_id = fide.and_then(|f| this.fides.get(f).copied());
            let p_id = pid.and_then(|id| this.provider_ids.get(id).copied());
            let resolved = if has_other_namespace {
                let mut resolved = None;
                for candidate in [u_id, f_id, p_id].into_iter().flatten() {
                    if resolved.is_some_and(|old| old != candidate) {
                        return Err(invalid("conflicting_player_identity"));
                    }
                    resolved = Some(candidate);
                }
                resolved
            } else {
                u_id
            };
            let id = if let Some(id) = resolved {
                let existing = &mut this.players[id];
                if has_other_namespace
                    && ((p_id.is_none()
                        && matches!((trimmed(existing.id.as_deref()), pid), (Some(a), Some(b)) if a != b))
                        || (f_id.is_none()
                            && matches!((valid_fide(existing.fide_id.as_deref()), fide), (Some(a), Some(b)) if a != b))
                        || (u_id.is_none()
                            && matches!((trimmed(Some(&existing.username)), user.as_ref()), (Some(a), Some(b)) if folded(a).as_ref() != b.as_ref())))
                {
                    return Err(invalid("conflicting_player_identity"));
                }
                if existing.id.is_none() {
                    existing.id = pid.map(str::to_owned);
                }
                if existing.username.is_empty() && !p.username.is_empty() {
                    existing.username = p.username.clone();
                }
                if existing.name.is_none() {
                    existing.name = p.name.clone();
                }
                if existing
                    .rating
                    .or(existing.elo)
                    .or(existing.elo_classical)
                    .or(existing.fide_rating)
                    .is_none()
                {
                    existing.rating = p.rating.or(p.elo).or(p.elo_classical).or(p.fide_rating);
                }
                if existing.fide_id.is_none() {
                    existing.fide_id = p.fide_id.clone();
                }
                if trimmed(existing.title.as_deref()).is_none() {
                    existing.title = nonempty(p.title.as_deref()).or_else(|| nonempty(game_title));
                }
                if existing.federation.is_none() {
                    existing.federation = p.federation.clone().or_else(|| p.fed.clone());
                }
                if existing.team.is_none() {
                    existing.team = p.team.clone();
                }
                id
            } else {
                if this.players.len() >= max_players {
                    return Err(limit_error());
                }
                let id = this.players.len();
                let mut cloned = p.clone();
                if cloned.id.is_none() {
                    cloned.id = pid.map(str::to_owned);
                }
                cloned.title = nonempty(cloned.title.as_deref()).or_else(|| nonempty(game_title));
                this.players.push(cloned);
                id
            };
            if u_id.is_none()
                && let Some(u) = user
            {
                this.users.insert(u.into_owned(), id);
            }
            if f_id.is_none()
                && let Some(f) = fide
            {
                this.fides.insert(f.into(), id);
            }
            if p_id.is_none()
                && let Some(pid_val) = pid
            {
                this.provider_ids.insert(pid_val.into(), id);
            }
        }
        Ok(this)
    }
    fn resolve(&self, p: &ChessComPlayer) -> Option<usize> {
        self.resolve_with_id(p, None)
    }
    fn resolve_with_id(&self, p: &ChessComPlayer, scalar_id: Option<&str>) -> Option<usize> {
        valid_fide(p.fide_id.as_deref())
            .and_then(|f| self.fides.get(f).copied())
            .or_else(|| {
                trimmed(Some(&p.username)).and_then(|u| self.users.get(folded(u).as_ref()).copied())
            })
            .or_else(|| {
                trimmed(p.id.as_deref())
                    .or_else(|| trimmed(scalar_id))
                    .and_then(|id| self.provider_ids.get(id).copied())
            })
    }
}
#[derive(Clone)]
struct Round<'a> {
    number: Option<String>,
    label: Option<String>,
    published: Option<&'a ChessComRound>,
    games: Vec<&'a ChessComRoomGame>,
}
fn round_number(round: &ChessComRound) -> Option<u32> {
    round.round_number.filter(|n| *n > 0).or_else(|| {
        if let Some(name) = trimmed(round.name.as_deref()) {
            name.strip_prefix("Round ")
                .unwrap_or(name)
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=1000).contains(n))
        } else {
            trimmed(round.slug.as_deref())
                .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|n| (1..=1000).contains(n))
        }
    })
}
struct RoundLookup<'a> {
    aliases: HashMap<&'a str, Option<usize>>,
    numeric: HashMap<u32, Option<usize>>,
}
impl<'a> RoundLookup<'a> {
    fn new(rounds: &'a [ChessComRound]) -> Self {
        let mut aliases = HashMap::new();
        let mut numeric = HashMap::new();
        for (i, p) in rounds.iter().enumerate() {
            for alias in [trimmed(p.id.as_deref()), trimmed(p.slug.as_deref())]
                .into_iter()
                .flatten()
            {
                aliases
                    .entry(alias)
                    .and_modify(|entry| {
                        if *entry != Some(i) {
                            *entry = None;
                        }
                    })
                    .or_insert(Some(i));
            }
            if let Some(n) = round_number(p) {
                numeric
                    .entry(n)
                    .and_modify(|entry| {
                        if *entry != Some(i) {
                            *entry = None;
                        }
                    })
                    .or_insert(Some(i));
            }
        }
        Self { aliases, numeric }
    }

    fn resolve(&self, game: &ChessComRoomGame) -> Result<Option<usize>, PlyResultsError> {
        let mut matched = None;
        for a in [
            trimmed(game.round_id.as_deref()),
            trimmed(game.round_slug.as_deref()),
        ]
        .into_iter()
        .flatten()
        {
            let candidate = self
                .aliases
                .get(a)
                .or_else(|| a.parse::<u32>().ok().and_then(|n| self.numeric.get(&n)));
            if let Some(x) = candidate {
                let idx = x.ok_or_else(|| invalid("ambiguous_round_reference"))?;
                if matched.is_some_and(|old| old != idx) {
                    return Err(invalid("ambiguous_round_reference"));
                }
                matched = Some(idx);
            }
        }
        Ok(matched)
    }
}
fn round_groups<'a>(
    r: &'a ChessComRoom,
    l: &RoomLimits,
    w: &mut Vec<ParseWarning>,
    game_identity_scope: RoomGameIdentityScope,
) -> Result<Vec<Round<'a>>, PlyResultsError> {
    let avg = r.games.len().div_ceil(r.rounds.len().max(1));
    let mut out: Vec<Round<'a>> = r
        .rounds
        .iter()
        .map(|round| {
            let num = round_number(round);
            let label = nonempty(round.name.as_deref())
                .or_else(|| num.map(|n| format!("Round {n}")))
                .or_else(|| nonempty(round.slug.as_deref()));
            let number = num.map(|n| n.to_string());
            if number.is_none() {
                warn(
                    w,
                    "round_number_unknown",
                    "A published round has no unambiguous number; its label is preserved.",
                );
            }
            Round {
                number,
                label,
                published: Some(round),
                games: Vec::with_capacity(avg),
            }
        })
        .collect();
    let lookup = RoundLookup::new(&r.rounds);
    let mut extra: HashMap<Option<&str>, usize> = HashMap::new();
    let mut ids: HashMap<&str, &ChessComRoomGame> = HashMap::with_capacity(r.games.len());
    let mut scoped_ids: HashMap<(usize, &str), &ChessComRoomGame> = HashMap::new();
    for g in &r.games {
        let scoped_round = if game_identity_scope == RoomGameIdentityScope::ResolvedRound {
            lookup.resolve(g)?
        } else {
            None
        };
        if let Some(id) = trimmed(g.id.as_deref()) {
            let prev = if let Some(round) = scoped_round {
                scoped_ids.insert((round, id), g)
            } else {
                ids.insert(id, g)
            };
            if let Some(prev) = prev {
                if prev != g {
                    return Err(invalid("conflicting_duplicate_game"));
                }
                warn(
                    w,
                    "duplicate_game",
                    "An identical repeated game was counted once.",
                );
                continue;
            }
        }
        if trimmed(g.id.as_deref()).is_none() {
            warn(
                w,
                "missing_game_identity",
                "A game lacks a stable ID; duplicate detection is incomplete.",
            );
        }
        let matched = if game_identity_scope == RoomGameIdentityScope::ResolvedRound {
            scoped_round
        } else {
            lookup.resolve(g)?
        };
        let idx = if let Some(i) = matched {
            i
        } else {
            let label = trimmed(g.round_id.as_deref()).or_else(|| trimmed(g.round_slug.as_deref()));
            if !r.rounds.is_empty() {
                warn(
                    w,
                    "unresolved_round",
                    "An unmatched game was retained in an unresolved round, not discarded.",
                );
            } else {
                warn(
                    w,
                    "derived_rounds",
                    "Round groups derived from game references are not official round numbers.",
                );
            }
            if let Some(i) = extra.get(&label) {
                *i
            } else {
                if out.len() >= l.max_rounds {
                    return Err(limit_error());
                }
                let i = out.len();
                extra.insert(label, i);
                out.push(Round {
                    number: None,
                    label: label.map(str::to_owned),
                    published: None,
                    games: vec![],
                });
                i
            }
        };
        out[idx].games.push(g);
    }
    for group in &mut out {
        group.games.sort_by_key(|g| {
            (
                g.board.or(g.table).unwrap_or(u32::MAX),
                g.id.as_deref().unwrap_or(""),
            )
        });
    }
    Ok(out)
}
fn room_title(r: &ChessComRoom) -> Option<String> {
    if let Some(event) = nonempty(r.event_name.as_deref()) {
        return Some(event);
    }
    let idx = nonempty(r.index_name.as_deref()).filter(|s| !s.eq_ignore_ascii_case("mainindex"));
    let name = nonempty(Some(&r.name));
    match (idx, name) {
        (Some(i), Some(n)) if !i.eq_ignore_ascii_case(&n) => Some(format!("{i} - {n}")),
        (Some(i), _) => Some(i),
        (None, n) => n,
    }
}
fn meta(r: &ChessComRoom) -> SheetMetadata {
    SheetMetadata {
        tournament_name: room_title(r),
        time_control: nonempty(r.time_control.as_deref())
            .or_else(|| nonempty(r.time_controls.as_deref())),
        location: nonempty(r.venue.as_deref()).or_else(|| nonempty(r.location.as_deref())),
        tournament_type: nonempty(r.format.as_deref())
            .or_else(|| nonempty(r.event_type.as_deref())),
        ..Default::default()
    }
}
fn board(g: &ChessComRoomGame) -> String {
    g.board
        .or(g.table)
        .map(|n| n.to_string())
        .unwrap_or_default()
}
fn round_date(r: &Round<'_>) -> Option<String> {
    r.published
        .and_then(|p| nonempty(p.start_at.as_deref()))
        .and_then(|s| s.split_once('T').map(|(a, _)| a.to_owned()))
}
fn round_time(r: &Round<'_>) -> Option<String> {
    r.published
        .and_then(|p| nonempty(p.start_at.as_deref()))
        .and_then(|s| s.split_once('T').map(|(_, b)| b.to_owned()))
}
fn standing_base(name: String) -> StandingRow {
    StandingRow {
        rank: None,
        rank_shared: false,
        start_no: None,
        name,
        federation: None,
        title: None,
        rating: None,
        fide_id: None,
        club_or_city: None,
        match_points: None,
        game_points: None,
        values: vec![],
    }
}
fn table(
    m: &SheetMetadata,
    kind: EventKind,
    columns: Vec<StandingsColumn>,
    rows: Vec<StandingRow>,
    mp: Option<String>,
    gp: &str,
) -> StandingsTable {
    StandingsTable {
        schema_version: SCHEMA_VERSION,
        kind,
        title: m.tournament_name.clone(),
        metadata: m.clone(),
        match_points_meaning: mp,
        game_points_meaning: Some(gp.into()),
        columns,
        rows,
        warnings: vec![],
    }
}
fn roster(
    m: &SheetMetadata,
    kind: EventKind,
    rows: &[StandingRow],
    player_ids: &[Option<usize>],
) -> (StartingListTable, Vec<Option<usize>>) {
    let mut indexed: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            (
                player_ids.get(i).copied().flatten(),
                StartingListRow {
                    start_no: None,
                    name: r.name.clone(),
                    title: nonempty(r.title.as_deref()),
                    federation: r.federation.clone(),
                    rating: r.rating.clone(),
                    fide_id: r.fide_id.clone(),
                    club_or_city: None,
                    values: vec![],
                },
            )
        })
        .collect();
    indexed.sort_by(|(_, a), (_, b)| {
        b.rating
            .as_deref()
            .and_then(|n| n.parse::<i64>().ok())
            .cmp(&a.rating.as_deref().and_then(|n| n.parse::<i64>().ok()))
            .then_with(|| key(&a.name).cmp(&key(&b.name)))
    });
    let mut out_ids = Vec::with_capacity(indexed.len());
    let mut out_rows = Vec::with_capacity(indexed.len());
    for (id, row) in indexed {
        out_ids.push(id);
        out_rows.push(row);
    }
    (
        StartingListTable {
            schema_version: SCHEMA_VERSION,
            kind,
            title: m.tournament_name.clone(),
            metadata: m.clone(),
            columns: vec![],
            rows: out_rows,
            warnings: vec![],
        },
        out_ids,
    )
}
#[derive(Default)]
struct Score {
    points: u64,
    wins: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoomFormatClass {
    SupportedIndividual,
    SupportedTeam,
    NonRankingIndividual,
    NonRankingTeam,
    UnsupportedIndividual,
    UnsupportedTeam,
    UnsupportedConflicting,
}
impl RoomFormatClass {
    fn standings_supported(self) -> bool {
        matches!(self, Self::SupportedIndividual | Self::SupportedTeam)
    }
    fn warning(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::SupportedIndividual | Self::SupportedTeam => None,
            Self::NonRankingIndividual | Self::NonRankingTeam => Some((
                "format_ranking_not_derived",
                "Knockout or match placements cannot be derived from aggregate game points alone; standings are withheld.",
            )),
            Self::UnsupportedConflicting => Some((
                "conflicting_event_format",
                "Event type and format conflict; standings are withheld.",
            )),
            Self::UnsupportedIndividual | Self::UnsupportedTeam => Some((
                "unsupported_event_type",
                "The event does not declare a supported Swiss, round-robin, or team-match ranking format; standings are withheld.",
            )),
        }
    }
}
pub(crate) fn classify_format_token(raw: &str) -> (&'static str, bool) {
    let n = key(raw).replace(['_', ' '], "-");
    if matches!(
        n.as_str(),
        "swiss" | "round-robin" | "roundrobin" | "double-round-robin"
    ) {
        ("ind_rank", false)
    } else if matches!(
        n.as_str(),
        "knockout" | "knock-out" | "knockout-double-elimination" | "ko-system" | "ko" | "match"
    ) {
        ("ind_norank", false)
    } else if n == "individual" {
        ("ind_generic", false)
    } else if matches!(
        n.as_str(),
        "team-swiss"
            | "team-round-robin"
            | "team-roundrobin"
            | "team-double-round-robin"
            | "team-match"
    ) {
        ("team_rank", true)
    } else if matches!(
        n.as_str(),
        "team-knockout"
            | "team-knock-out"
            | "team-ko"
            | "team-ko-system"
            | "team-double-elimination"
            | "team-bracket"
    ) {
        ("team_norank", true)
    } else if n == "team" {
        ("team_generic", true)
    } else if n.contains("team") {
        ("team_unknown", true)
    } else {
        ("ind_unknown", false)
    }
}
fn room_format_class(r: &ChessComRoom, ix: &IdentityIndex) -> RoomFormatClass {
    let et = trimmed(r.event_type.as_deref()).map(classify_format_token);
    let fm = trimmed(r.format.as_deref()).map(classify_format_token);
    match (et, fm) {
        (Some(("ind_rank", _)), None)
        | (None, Some(("ind_rank", _)))
        | (Some(("ind_generic", _)), Some(("ind_rank", _)))
        | (Some(("ind_rank", _)), Some(("ind_generic", _)))
        | (Some(("ind_rank", _)), Some(("ind_rank", _))) => RoomFormatClass::SupportedIndividual,
        (Some(("team_rank", _)), None)
        | (None, Some(("team_rank", _)))
        | (Some(("team_generic", _)), Some(("team_rank", _)))
        | (Some(("team_rank", _)), Some(("team_generic", _)))
        | (Some(("team_generic", _)), Some(("ind_rank", _)))
        | (Some(("ind_rank", _)), Some(("team_generic", _)))
        | (Some(("team_rank", _)), Some(("ind_rank", _)))
        | (Some(("team_rank", _)), Some(("team_rank", _))) => RoomFormatClass::SupportedTeam,
        (Some(("ind_norank", _)), None)
        | (None, Some(("ind_norank", _)))
        | (Some(("ind_generic", _)), Some(("ind_norank", _)))
        | (Some(("ind_norank", _)), Some(("ind_generic", _)))
        | (Some(("ind_norank", _)), Some(("ind_norank", _))) => {
            RoomFormatClass::NonRankingIndividual
        }
        (Some(("team_norank", _)), None)
        | (None, Some(("team_norank", _)))
        | (Some(("team_generic", _)), Some(("team_norank", _)))
        | (Some(("team_norank", _)), Some(("team_generic", _)))
        | (Some(("team_generic", _)), Some(("ind_norank", _)))
        | (Some(("ind_norank", _)), Some(("team_generic", _)))
        | (Some(("team_norank", _)), Some(("ind_norank", _)))
        | (Some(("team_norank", _)), Some(("team_norank", _))) => RoomFormatClass::NonRankingTeam,
        (Some(("ind_generic", _)), None)
        | (None, Some(("ind_generic", _)))
        | (Some(("ind_generic", _)), Some(("ind_generic", _)))
        | (Some(("ind_unknown", _)), None)
        | (None, Some(("ind_unknown", _))) => RoomFormatClass::UnsupportedIndividual,
        (Some(("team_generic", _)), None)
        | (None, Some(("team_generic", _)))
        | (Some(("team_generic", _)), Some(("team_generic", _)))
        | (Some(("team_unknown", _)), None)
        | (None, Some(("team_unknown", _))) => RoomFormatClass::UnsupportedTeam,
        (Some(_), Some(_)) => RoomFormatClass::UnsupportedConflicting,
        (Some((_, true)), None) | (None, Some((_, true))) => RoomFormatClass::UnsupportedTeam,
        (Some((_, false)), None) | (None, Some((_, false))) => {
            RoomFormatClass::UnsupportedIndividual
        }
        (None, None) => {
            if inferred_team_kind(r, ix) {
                RoomFormatClass::UnsupportedTeam
            } else {
                RoomFormatClass::UnsupportedIndividual
            }
        }
    }
}
fn inferred_team_kind(r: &ChessComRoom, ix: &IdentityIndex) -> bool {
    !r.games.is_empty()
        && r.games.iter().all(|g| {
            let side = |p: &ChessComPlayer, t: Option<&str>| {
                nonempty(t).or_else(|| {
                    ix.resolve(p)
                        .and_then(|id| ix.players.get(id))
                        .and_then(|p| nonempty(p.team.as_deref()))
                })
            };
            let a = side(&g.white, g.white_team.as_deref());
            let b = side(&g.black, g.black_team.as_deref());
            match (a, b) {
                (Some(a), Some(b)) => {
                    key(&a) != key(&b)
                        && key(&a) != key(&g.white.username)
                        && key(&a) != key(&display(&g.white))
                        && key(&b) != key(&g.black.username)
                        && key(&b) != key(&display(&g.black))
                }
                _ => false,
            }
        })
}
fn tiebreak_override_positions(
    r: &ChessComRoom,
    ix: &IdentityIndex,
    scores: &[Score],
    non_ranking: bool,
    w: &mut Vec<ParseWarning>,
) -> Option<Vec<Option<usize>>> {
    if non_ranking {
        return None;
    }
    let raw = trimmed(r.tiebreaks_override.as_deref())?;
    let mut positions = vec![None; scores.len()];
    let mut seen = BTreeSet::new();
    let mut prev_points: Option<u64> = None;
    let mut count = 0usize;
    for line in raw.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let Some(&idx) = ix.provider_ids.get(line) else {
            warn(
                w,
                "tiebreaks_override_ignored",
                "Provider tiebreaksOverride contains an unresolved player ID; derived tiebreak order is used.",
            );
            return None;
        };
        if !seen.insert(idx) {
            warn(
                w,
                "tiebreaks_override_ignored",
                "Provider tiebreaksOverride contains duplicate player IDs; derived tiebreak order is used.",
            );
            return None;
        }
        let pts = scores[idx].points;
        if prev_points.is_some_and(|old| old < pts) {
            warn(
                w,
                "tiebreaks_override_ignored",
                "Provider tiebreaksOverride contradicts observed game point order; derived tiebreak order is used.",
            );
            return None;
        }
        prev_points = Some(pts);
        positions[idx] = Some(count);
        count += 1;
    }
    if count == 0 {
        None
    } else {
        warn(
            w,
            "tiebreaks_override_applied",
            "Provider tiebreaksOverride ordering was applied for tied observed scores; standings remain non-authoritative.",
        );
        Some(positions)
    }
}
type PairingGameIdMap = Vec<Vec<GameSideRef>>;
#[derive(Debug, Clone)]
pub(crate) struct GameSideRef {
    pub(crate) game_id: Option<String>,
    pub(crate) first_player: Option<usize>,
    pub(crate) second_player: Option<usize>,
    pub(crate) first_bye: bool,
    pub(crate) second_bye: bool,
    pub(crate) result: Option<String>,
    pub(crate) game_status: Option<GameStatus>,
}
#[derive(Debug, Clone, Default)]
pub(crate) struct RoomIdentityMap {
    pub(crate) players: Vec<ChessComPlayer>,
    pub(crate) standings_players: Vec<Option<usize>>,
    pub(crate) starting_list_players: Vec<Option<usize>>,
    pub(crate) individual_games: PairingGameIdMap,
    pub(crate) team_board_games: Vec<Vec<Vec<GameSideRef>>>,
    pub(crate) standings_supported: bool,
}
struct IndividualProjection {
    include_pairings: bool,
    include_identity_map: bool,
}
#[allow(clippy::type_complexity)]
fn individual(
    r: &ChessComRoom,
    ix: &IdentityIndex,
    groups: &[Round<'_>],
    m: &SheetMetadata,
    w: &mut Vec<ParseWarning>,
    projection: IndividualProjection,
    format_class: RoomFormatClass,
) -> Result<
    (
        StandingsTable,
        RoomPairings,
        bool,
        Vec<Option<usize>>,
        PairingGameIdMap,
    ),
    PlyResultsError,
> {
    let IndividualProjection {
        include_pairings,
        include_identity_map,
    } = projection;
    let mut scores: Vec<Score> = (0..ix.players.len()).map(|_| Score::default()).collect();
    let mut rounds = Vec::with_capacity(if include_pairings { groups.len() } else { 0 });
    let mut game_id_map: PairingGameIdMap =
        Vec::with_capacity(if include_identity_map && include_pairings {
            groups.len()
        } else {
            0
        });
    let mut scored_games: Vec<(usize, usize, u8, u8)> = Vec::with_capacity(r.games.len());
    for group in groups {
        let mut rows = Vec::with_capacity(if include_pairings {
            group.games.len()
        } else {
            0
        });
        let mut row_ids = Vec::with_capacity(if include_identity_map && include_pairings {
            group.games.len()
        } else {
            0
        });
        for g in &group.games {
            let (white_bye, black_bye) = game_bye_sides(g);
            let (status, score) = result_status_with_byes(g, w, white_bye, black_bye);
            let a = if white_bye {
                None
            } else {
                ix.resolve_with_id(&g.white, g.white_id.as_deref())
            };
            let b = if black_bye {
                None
            } else {
                ix.resolve_with_id(&g.black, g.black_id.as_deref())
            };
            let expected_missing_bye = status == PairingStatus::Bye
                && (white_bye || black_bye || (a.is_none() || b.is_none()));
            if !expected_missing_bye && (a.is_none() || b.is_none()) {
                warn(
                    w,
                    "unresolved_player_identity",
                    "A missing or ambiguous participant identity was not added to standings.",
                );
            }
            if a.is_some() && a == b {
                return Err(invalid("self_pairing"));
            }
            if status == PairingStatus::Bye {
                if let Some((x, y)) = score {
                    if let Some(id) = a {
                        scores[id].points += x;
                    }
                    if let Some(id) = b {
                        scores[id].points += y;
                    }
                }
            } else if let (Some(a), Some(b), Some((x, y))) = (&a, &b, score) {
                for (id, pts) in [(a, x), (b, y)] {
                    let s = &mut scores[*id];
                    s.points += pts;
                    s.wins += u64::from(status == PairingStatus::Played && pts == 4);
                }
                scored_games.push((*a, *b, x as u8, y as u8));
            }
            if include_pairings {
                let pa = a.and_then(|id| ix.players.get(id)).unwrap_or(&g.white);
                let pb = b.and_then(|id| ix.players.get(id)).unwrap_or(&g.black);
                if include_identity_map {
                    row_ids.push(GameSideRef {
                        game_id: nonempty(g.id.as_deref()),
                        first_player: a,
                        second_player: b,
                        first_bye: white_bye,
                        second_bye: black_bye,
                        result: nonempty(g.result.as_deref()),
                        game_status: canonical_unplayed_status(g),
                    });
                }
                rows.push(IndividualPairingRow {
                    board: board(g),
                    white_start_no: None,
                    white_title: if white_bye {
                        None
                    } else {
                        nonempty(pa.title.as_deref()).or_else(|| nonempty(g.white_title.as_deref()))
                    },
                    white_name: if white_bye {
                        String::new()
                    } else {
                        display(pa)
                    },
                    white_federation: if white_bye {
                        None
                    } else {
                        pa.federation.clone().or_else(|| pa.fed.clone())
                    },
                    white_rating: if white_bye {
                        None
                    } else {
                        rating(pa).or_else(|| g.white_elo.map(|n| n.to_string()))
                    },
                    white_pts: None,
                    black_start_no: None,
                    black_title: if black_bye {
                        None
                    } else {
                        nonempty(pb.title.as_deref()).or_else(|| nonempty(g.black_title.as_deref()))
                    },
                    black_raw_label: None,
                    black_name: if black_bye {
                        None
                    } else {
                        let n = display(pb);
                        (!n.is_empty()).then_some(n)
                    },
                    black_federation: if black_bye {
                        None
                    } else {
                        pb.federation.clone().or_else(|| pb.fed.clone())
                    },
                    black_rating: if black_bye {
                        None
                    } else {
                        rating(pb).or_else(|| g.black_elo.map(|n| n.to_string()))
                    },
                    black_pts: None,
                    result: nonempty(g.result.as_deref()),
                    status,
                });
            }
        }
        if include_pairings {
            rounds.push(IndividualPairingRound {
                round: group.number.clone(),
                label: group.label.clone(),
                date: round_date(group),
                time: round_time(group),
                rows,
            });
            if include_identity_map {
                game_id_map.push(row_ids);
            }
        }
    }
    let mut sb_scores = vec![0u64; scores.len()];
    for (a, b, x, y) in scored_games {
        sb_scores[a] += scores[b].points * u64::from(x) / 4;
        sb_scores[b] += scores[a].points * u64::from(y) / 4;
    }
    let withhold_standings = !format_class.standings_supported();
    if let Some((code, msg)) = format_class.warning() {
        warn(w, code, msg);
    }
    let override_pos = tiebreak_override_positions(r, ix, &scores, withhold_standings, w);
    let override_applied = override_pos.is_some();
    let mut computed = Vec::with_capacity(scores.len());
    for (id, s) in scores.iter().enumerate() {
        let p = &ix.players[id];
        let sb = sb_scores[id];
        let ov = override_pos.as_ref().and_then(|v| v[id]);
        let mut row = standing_base(display(p));
        row.title = nonempty(p.title.as_deref());
        row.federation = p.federation.clone().or_else(|| p.fed.clone());
        row.rating = rating(p);
        row.fide_id = p.fide_id.clone();
        row.match_points = None;
        row.game_points = Some(points(s.points));
        row.values = vec![Some(points(sb)), Some(s.wins.to_string())];
        computed.push((id, s.points, ov, sb, s.wins, key(&row.name), row));
    }
    computed.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.2.unwrap_or(usize::MAX).cmp(&b.2.unwrap_or(usize::MAX)))
            .then_with(|| (b.3, b.4).cmp(&(a.3, a.4)))
            .then_with(|| a.5.cmp(&b.5))
            .then_with(|| a.0.cmp(&b.0))
    });
    let mut last = None;
    let mut rank = 0;
    let mut rows: Vec<StandingRow> = Vec::with_capacity(computed.len());
    let mut standings_players: Vec<Option<usize>> = Vec::with_capacity(if include_identity_map {
        computed.len()
    } else {
        0
    });
    for (i, (id, p, ov, sb, win, _, mut row)) in computed.into_iter().enumerate() {
        if withhold_standings {
            row.rank = None;
            row.rank_shared = false;
        } else {
            let k = (p, ov, sb, win);
            if last == Some(k) {
                row.rank_shared = true;
                if let Some(prev) = rows.last_mut() {
                    prev.rank_shared = true;
                }
            } else {
                rank = i + 1;
                last = Some(k);
            }
            row.rank = Some(rank.to_string());
        }
        if include_identity_map {
            standings_players.push(Some(id));
        }
        rows.push(row);
    }
    let cols = vec![
        StandingsColumn {
            key: "sb".into(),
            label: "SB".into(),
            meaning: Some("Derived Sonneborn-Berger from observed opponent totals".into()),
        },
        StandingsColumn {
            key: "wins".into(),
            label: "W".into(),
            meaning: Some("Observed played wins, excluding non-played awards".into()),
        },
    ];
    let standings = table(
        m,
        EventKind::Player,
        cols,
        rows,
        None,
        "Observed game points",
    );
    let pairings = RoomPairings::Individual(IndividualPairingsTable {
        schema_version: SCHEMA_VERSION,
        title: m.tournament_name.clone(),
        metadata: m.clone(),
        rounds,
        warnings: vec![],
    });
    Ok((
        standings,
        pairings,
        override_applied,
        standings_players,
        game_id_map,
    ))
}
#[derive(Default)]
struct TeamScore {
    label: String,
    game: u64,
    matches: u64,
    scored_boards: u64,
    finished: u64,
}
fn parse_score_quarter(raw: &str) -> Option<u64> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if t == "½" {
        return Some(2);
    }
    if let Some((num_s, den_s)) = t.split_once('/') {
        let num_s = num_s.trim();
        let den_s = den_s.trim();
        if num_s.is_empty()
            || den_s.is_empty()
            || !num_s.bytes().all(|b| b.is_ascii_digit())
            || !den_s.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let num = num_s.parse::<u64>().ok()?;
        let den = den_s.parse::<u64>().ok()?;
        if !matches!(den, 1 | 2 | 4) || num > 1000 * den || !(num * 4).is_multiple_of(den) {
            return None;
        }
        return Some((num * 4) / den);
    }
    if let Some((whole_s, frac_s)) = t.split_once('.') {
        if whole_s.is_empty()
            || frac_s.is_empty()
            || !whole_s.bytes().all(|b| b.is_ascii_digit())
            || !frac_s.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        let whole = whole_s.parse::<u64>().ok()?;
        let frac_trimmed = frac_s.trim_end_matches('0');
        let frac_q = match frac_trimmed {
            "" => 0,
            "25" => 1,
            "5" => 2,
            "75" => 3,
            _ => return None,
        };
        if whole > 1000 || (whole == 1000 && frac_q > 0) {
            return None;
        }
        return whole.checked_mul(4)?.checked_add(frac_q);
    }
    if t.bytes().all(|b| b.is_ascii_digit()) {
        let whole = t.parse::<u64>().ok()?;
        if whole > 1000 {
            return None;
        }
        return whole.checked_mul(4);
    }
    None
}
fn parse_compound_scoring(s: &str) -> Option<[u64; 3]> {
    if !s.contains('(') {
        return None;
    }
    let mut team_rule: Option<[u64; 3]> = None;
    let mut board_rule = false;
    for part in s.split(',') {
        let part = part.trim();
        let (tag, rest) = part.split_once('(')?;
        let inner = rest.strip_suffix(')')?;
        let vals: Option<Vec<u64>> = inner.split_whitespace().map(parse_score_quarter).collect();
        let vals = vals?;
        match tag.trim().to_ascii_lowercase().as_str() {
            "t" => {
                if team_rule.is_some()
                    || vals.len() != 3
                    || !(vals[0] >= vals[1] && vals[1] >= vals[2])
                {
                    return None;
                }
                team_rule = Some([vals[0], vals[1], vals[2]]);
            }
            "w" => {
                // Board results are decoded in standard quarter-point units.
                // Nonstandard board scoring must not be labeled supported.
                if board_rule || !(vals.as_slice() == [4, 2, 0] || vals.as_slice() == [4, 2]) {
                    return None;
                }
                board_rule = true;
            }
            _ => return None,
        }
    }
    team_rule
}
fn scoring(r: &ChessComRoom, w: &mut Vec<ParseWarning>) -> (Option<[u64; 3]>, String) {
    let Some(s) = nonempty(r.scoring.as_deref()) else {
        warn(
            w,
            "assumed_match_scoring",
            "No match scoring was published; standard 2/1/0 is an explicit derivation assumption.",
        );
        return (Some([8, 4, 0]), "assumed 2-1-0".into());
    };
    if let Some(rule) = parse_compound_scoring(&s) {
        return (Some(rule), format!("published {s}"));
    }
    let values: Option<Vec<u64>> = s.split('-').map(parse_score_quarter).collect();
    if let Some(v) = &values {
        if v.len() == 3 && v[0] >= v[1] && v[1] >= v[2] {
            return (Some([v[0], v[1], v[2]]), format!("published {s}"));
        }
        if v.as_slice() == [4, 2] {
            warn(
                w,
                "assumed_match_scoring",
                "Published scoring describes game points only; standard 2/1/0 team match scoring is an explicit derivation assumption.",
            );
            return (Some([8, 4, 0]), format!("assumed 2-1-0 (game scoring {s})"));
        }
    }
    warn(
        w,
        "unknown_match_scoring",
        "Unsupported match scoring; match points withheld.",
    );
    (None, "unknown".into())
}
fn project_team_board(
    g: &ChessComRoomGame,
    white_home: bool,
    ix: &IdentityIndex,
    status: PairingStatus,
) -> BoardPairingRow {
    let w_name = ix
        .resolve_with_id(&g.white, g.white_id.as_deref())
        .and_then(|id| ix.players.get(id))
        .map(display)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| display(&g.white));
    let b_name = ix
        .resolve_with_id(&g.black, g.black_id.as_deref())
        .and_then(|id| ix.players.get(id))
        .map(display)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| display(&g.black));
    let (h, a, h_name, a_name, h_title, a_title, hc, ac) = if white_home {
        (
            &g.white,
            &g.black,
            &w_name,
            &b_name,
            nonempty(g.white.title.as_deref()).or_else(|| nonempty(g.white_title.as_deref())),
            nonempty(g.black.title.as_deref()).or_else(|| nonempty(g.black_title.as_deref())),
            BoardColor::White,
            BoardColor::Black,
        )
    } else {
        (
            &g.black,
            &g.white,
            &b_name,
            &w_name,
            nonempty(g.black.title.as_deref()).or_else(|| nonempty(g.black_title.as_deref())),
            nonempty(g.white.title.as_deref()).or_else(|| nonempty(g.white_title.as_deref())),
            BoardColor::Black,
            BoardColor::White,
        )
    };
    BoardPairingRow {
        board: board(g),
        home_title: h_title,
        home_name: h_name.clone(),
        home_rating: rating(h),
        home_color: hc,
        away_title: a_title,
        away_name: a_name.clone(),
        away_rating: rating(a),
        away_color: ac,
        white_name: nonempty(Some(&w_name)),
        black_name: nonempty(Some(&b_name)),
        result: nonempty(g.result.as_deref()),
        status,
    }
}
fn team_affiliation(
    ix: &IdentityIndex,
    p: &ChessComPlayer,
    explicit: Option<&str>,
    warnings: &mut Vec<ParseWarning>,
) -> Option<String> {
    let roster = ix
        .resolve(p)
        .and_then(|id| ix.players.get(id))
        .and_then(|p| nonempty(p.team.as_deref()))
        .or_else(|| nonempty(p.team.as_deref()));
    let published = nonempty(explicit);
    if let (Some(a), Some(b)) = (&roster, &published)
        && key(a) != key(b)
    {
        warn(
            warnings,
            "conflicting_team_affiliation",
            "Roster and game team labels differ; participant roster affiliations determine board colors and score attribution.",
        );
    }
    roster.or(published)
}
// Partial observations must not infer a player's team from another game
// which may itself subsequently be quarantined. Use independent roster keys
// and current occurrence claims, not a mutable merged-player team field.
#[derive(Default)]
struct StableTeamAffiliations {
    users: HashMap<String, Option<String>>,
    fides: HashMap<String, Option<String>>,
    provider_ids: HashMap<String, Option<String>>,
}
impl StableTeamAffiliations {
    fn new(roster: &[ChessComPlayer]) -> Self {
        let mut out = Self::default();
        fn record(map: &mut HashMap<String, Option<String>>, id: String, team: &str) {
            map.entry(id)
                .and_modify(|v| {
                    if v.as_ref().is_some_and(|known| key(known) != key(team)) {
                        *v = None;
                    }
                })
                .or_insert_with(|| Some(team.to_owned()));
        }
        for p in roster {
            let Some(team) = trimmed(p.team.as_deref()) else {
                continue;
            };
            if let Some(user) = trimmed(Some(&p.username)) {
                record(&mut out.users, folded(user).into_owned(), team);
            }
            if let Some(fide) = valid_fide(p.fide_id.as_deref()) {
                record(&mut out.fides, fide.to_string(), team);
            }
            if let Some(pid) = trimmed(p.id.as_deref()) {
                record(&mut out.provider_ids, pid.to_string(), team);
            }
        }
        out
    }

    fn resolve(&self, p: &ChessComPlayer, explicit: Option<&str>) -> Result<Option<String>, ()> {
        let mut known: Option<&str> = None;
        for entry in [
            trimmed(Some(&p.username)).and_then(|u| self.users.get(folded(u).as_ref())),
            valid_fide(p.fide_id.as_deref()).and_then(|f| self.fides.get(f)),
            trimmed(p.id.as_deref()).and_then(|id| self.provider_ids.get(id)),
        ]
        .into_iter()
        .flatten()
        {
            let team = entry.as_deref().ok_or(())?;
            if known.is_some_and(|old| key(old) != key(team)) {
                return Err(());
            }
            known = Some(team);
        }
        if let Some(team) = known {
            return Ok(Some(team.to_owned()));
        }
        let direct = trimmed(p.team.as_deref());
        let published = trimmed(explicit);
        if let (Some(a), Some(b)) = (direct, published)
            && key(a) != key(b)
        {
            return Err(());
        }
        Ok(direct.or(published).map(str::to_owned))
    }
}

#[derive(Default)]
struct CompletionGuard {
    blocked_rounds: BTreeSet<usize>,
    block_all: bool,
}
impl CompletionGuard {
    fn allows(&self, round: usize) -> bool {
        !self.block_all && !self.blocked_rounds.contains(&round)
    }
}

struct TeamProjection<'a> {
    include_pairings: bool,
    include_identity_map: bool,
    completion_guard: Option<&'a CompletionGuard>,
    stable_affiliations: Option<&'a StableTeamAffiliations>,
}
#[allow(clippy::type_complexity)]
fn team(
    r: &ChessComRoom,
    ix: &IdentityIndex,
    groups: &[Round<'_>],
    m: &SheetMetadata,
    w: &mut Vec<ParseWarning>,
    projection: TeamProjection<'_>,
    format_class: RoomFormatClass,
) -> Result<
    (
        StandingsTable,
        RoomPairings,
        String,
        Vec<Vec<Vec<GameSideRef>>>,
    ),
    PlyResultsError,
> {
    let TeamProjection {
        include_pairings,
        include_identity_map,
        completion_guard,
        stable_affiliations,
    } = projection;
    let (rules, scoring_basis) = scoring(r, w);
    let mut teams: BTreeMap<String, TeamScore> = BTreeMap::new();
    for p in &r.players {
        if let Some(t) = nonempty(p.team.as_deref()) {
            teams.entry(key(&t)).or_insert(TeamScore {
                label: t,
                ..Default::default()
            });
        }
    }
    let global_board_numbering = !r.games.is_empty()
        && r.games
            .iter()
            .all(|g| g.table.is_some() && g.table == g.board);
    let mut rounds = vec![];
    let mut team_board_map: Vec<Vec<Vec<GameSideRef>>> = vec![];
    for (group_index, group) in groups.iter().enumerate() {
        // Table identifiers are scoped to a round AND the unordered team pair.
        // A conflict is reported, never silently combined.
        type Fixture<'a> = (String, String, Vec<(&'a ChessComRoomGame, bool)>);
        let mut fixtures: BTreeMap<(Option<u32>, String, String), Fixture<'_>> = BTreeMap::new();
        let mut table_pairs: BTreeMap<u32, (String, String)> = BTreeMap::new();
        let mut unresolved = Vec::new();
        for g in &group.games {
            let (a, b) = if let Some(stable) = stable_affiliations {
                (
                    stable
                        .resolve(&g.white, g.white_team.as_deref())
                        .map_err(|_| invalid("conflicting_team_affiliation"))?,
                    stable
                        .resolve(&g.black, g.black_team.as_deref())
                        .map_err(|_| invalid("conflicting_team_affiliation"))?,
                )
            } else {
                (
                    team_affiliation(ix, &g.white, g.white_team.as_deref(), w),
                    team_affiliation(ix, &g.black, g.black_team.as_deref(), w),
                )
            };
            let (a, b) = match (a, b) {
                (Some(a), Some(b)) => (a, b),
                (a, b) => {
                    warn(
                        w,
                        "unresolved_team",
                        "A game lacks team affiliation; its board is preserved without attributing match points.",
                    );
                    unresolved.push((*g, a.unwrap_or_default(), b.unwrap_or_default()));
                    continue;
                }
            };
            let ka = key(&a);
            let kb = key(&b);
            if ka == kb {
                return Err(invalid("same_team_game"));
            }
            let (lo, hi) = if ka < kb {
                (ka.clone(), kb.clone())
            } else {
                (kb.clone(), ka.clone())
            };
            let match_table = (!global_board_numbering).then_some(g.table).flatten();
            if let Some(n) = match_table
                && table_pairs
                    .insert(n, (lo.clone(), hi.clone()))
                    .is_some_and(|old| old != (lo.clone(), hi.clone()))
            {
                warn(
                    w,
                    "conflicting_table_teams",
                    "A table number refers to multiple team pairs; kept separate.",
                );
            }
            let entry = fixtures
                .entry((match_table, lo, hi))
                .or_insert((a, b, vec![]));
            let white_home = key(&entry.0) == ka;
            entry.2.push((g, white_home));
        }
        let mut rows = vec![];
        let mut round_board_map: Vec<Vec<GameSideRef>> = vec![];
        for ((table_no, _, _), (home, away, games)) in fixtures {
            let mut sums = [0u64; 2];
            let mut scored = 0usize;
            let mut boards = vec![];
            let mut match_board_map: Vec<GameSideRef> = vec![];
            let mut board_ids = BTreeSet::new();
            let mut duplicate_board = false;
            for (g, white_home) in &games {
                if let Some(no) = g.board
                    && !board_ids.insert(no)
                {
                    duplicate_board = true;
                }
                let (status, score) = result_status(g, w);
                if let Some((a, b)) = score {
                    scored += 1;
                    if *white_home {
                        sums[0] += a;
                        sums[1] += b;
                    } else {
                        sums[0] += b;
                        sums[1] += a;
                    }
                }
                if include_pairings {
                    if include_identity_map {
                        let white_bye = is_explicit_bye_player(
                            &g.white,
                            g.metadata
                                .as_ref()
                                .and_then(|m| m.source_white_name.as_deref()),
                        );
                        let black_bye = is_explicit_bye_player(
                            &g.black,
                            g.metadata
                                .as_ref()
                                .and_then(|m| m.source_black_name.as_deref()),
                        );
                        let w_ix = if white_bye {
                            None
                        } else {
                            ix.resolve_with_id(&g.white, g.white_id.as_deref())
                        };
                        let b_ix = if black_bye {
                            None
                        } else {
                            ix.resolve_with_id(&g.black, g.black_id.as_deref())
                        };
                        let (fp, sp, fb, sb) = if *white_home {
                            (w_ix, b_ix, white_bye, black_bye)
                        } else {
                            (b_ix, w_ix, black_bye, white_bye)
                        };
                        match_board_map.push(GameSideRef {
                            game_id: nonempty(g.id.as_deref()),
                            first_player: fp,
                            second_player: sp,
                            first_bye: fb,
                            second_bye: sb,
                            result: nonempty(g.result.as_deref()),
                            game_status: canonical_unplayed_status(g),
                        });
                    }
                    boards.push(project_team_board(g, *white_home, ix, status));
                }
            }
            if duplicate_board {
                warn(
                    w,
                    "duplicate_match_board",
                    "Multiple games share a match board; match points withheld.",
                );
            }
            let expected = r.expected_boards.map(|n| n as usize);
            let complete_by_count = expected.is_some_and(|n| n > 0 && n == games.len());
            let complete_by_round =
                group.published.is_some_and(|p| p.finished == Some(true)) && expected.is_none();
            let complete = completion_guard.is_none_or(|guard| guard.allows(group_index))
                && !duplicate_board
                && !games.is_empty()
                && scored == games.len()
                && (complete_by_count || complete_by_round);
            if !complete {
                warn(
                    w,
                    "partial_team_match",
                    "Observed board scores are provisional; incomplete matches receive no final match points.",
                );
            }
            let gain = if complete {
                rules.map(|v| match sums[0].cmp(&sums[1]) {
                    std::cmp::Ordering::Greater => [v[0], v[2]],
                    std::cmp::Ordering::Less => [v[2], v[0]],
                    std::cmp::Ordering::Equal => [v[1], v[1]],
                })
            } else {
                None
            };
            for (i, name) in [&home, &away].into_iter().enumerate() {
                let t = teams.entry(key(name)).or_insert(TeamScore {
                    label: name.clone(),
                    ..Default::default()
                });
                t.game += sums[i];
                t.scored_boards += scored as u64;
                if let Some(g) = gain {
                    t.matches += g[i];
                    t.finished += 1;
                }
            }
            if include_pairings {
                if include_identity_map {
                    round_board_map.push(match_board_map);
                }
                rows.push(TeamPairingRow {
                    board: table_no.map(|n| n.to_string()).unwrap_or_default(),
                    white_team: home.clone(),
                    white_team_raw: home,
                    white_federation: None,
                    white_start_no: None,
                    black_team: away.clone(),
                    black_team_raw: away,
                    black_federation: None,
                    black_start_no: None,
                    white_mp: gain.map(|g| points(g[0])),
                    black_mp: gain.map(|g| points(g[1])),
                    white_pts: (scored > 0).then(|| points(sums[0])),
                    black_pts: (scored > 0).then(|| points(sums[1])),
                    result: (scored > 0)
                        .then(|| format!("{} : {}", points(sums[0]), points(sums[1]))),
                    status: if complete {
                        PairingStatus::Played
                    } else {
                        PairingStatus::Unplayed
                    },
                    boards,
                });
            }
        }
        for (g, home, away) in unresolved {
            let (status, _) = result_status(g, w);
            if include_pairings {
                if include_identity_map {
                    let white_bye = is_explicit_bye_player(
                        &g.white,
                        g.metadata
                            .as_ref()
                            .and_then(|m| m.source_white_name.as_deref()),
                    );
                    let black_bye = is_explicit_bye_player(
                        &g.black,
                        g.metadata
                            .as_ref()
                            .and_then(|m| m.source_black_name.as_deref()),
                    );
                    round_board_map.push(vec![GameSideRef {
                        game_id: nonempty(g.id.as_deref()),
                        first_player: if white_bye {
                            None
                        } else {
                            ix.resolve_with_id(&g.white, g.white_id.as_deref())
                        },
                        second_player: if black_bye {
                            None
                        } else {
                            ix.resolve_with_id(&g.black, g.black_id.as_deref())
                        },
                        first_bye: white_bye,
                        second_bye: black_bye,
                        result: nonempty(g.result.as_deref()),
                        game_status: canonical_unplayed_status(g),
                    }]);
                }
                rows.push(TeamPairingRow {
                    board: g.table.map(|n| n.to_string()).unwrap_or_default(),
                    white_team: home.clone(),
                    white_team_raw: home,
                    white_federation: None,
                    white_start_no: None,
                    black_team: away.clone(),
                    black_team_raw: away,
                    black_federation: None,
                    black_start_no: None,
                    white_mp: None,
                    black_mp: None,
                    white_pts: None,
                    black_pts: None,
                    result: None,
                    status: PairingStatus::Unplayed,
                    boards: vec![project_team_board(g, true, ix, status)],
                });
            }
        }
        if include_pairings {
            rounds.push(PairingRound {
                round: group.number.clone(),
                label: group.label.clone(),
                date: round_date(group),
                time: round_time(group),
                rows,
            });
            if include_identity_map {
                team_board_map.push(round_board_map);
            }
        }
    }
    let mut sorted: Vec<_> = teams.into_values().collect();
    sorted.sort_by(|a, b| {
        (b.matches, b.game)
            .cmp(&(a.matches, a.game))
            .then_with(|| key(&a.label).cmp(&key(&b.label)))
    });
    let withhold_standings = !format_class.standings_supported()
        || sorted.iter().all(|t| t.finished == 0)
        || rules.is_none();
    if withhold_standings && format_class.standings_supported() {
        warn(
            w,
            "team_ranking_not_derived",
            "No completed match points with a supported scoring rule; rankings withheld.",
        );
    }
    if let Some((code, msg)) = format_class.warning() {
        warn(w, code, msg);
    }
    let mut rows: Vec<StandingRow> = vec![];
    let mut last = None;
    let mut rank = 0;
    for (i, t) in sorted.into_iter().enumerate() {
        let k = (t.matches, t.game);
        let mut row = standing_base(t.label);
        if withhold_standings {
            row.rank = None;
            row.rank_shared = false;
            row.match_points = None;
        } else {
            if last == Some(k) {
                row.rank_shared = true;
                if let Some(prev) = rows.last_mut() {
                    prev.rank_shared = true;
                }
            } else {
                rank = i + 1;
                last = Some(k);
            }
            row.rank = Some(rank.to_string());
            row.match_points = (rules.is_some() && t.finished > 0).then(|| points(t.matches));
        }
        row.game_points = (t.scored_boards > 0).then(|| points(t.game));
        rows.push(row);
    }
    let standings = table(
        m,
        EventKind::Team,
        vec![],
        rows,
        (!withhold_standings).then(|| format!("Derived completed-match points ({scoring_basis})")),
        "Observed game points (sum of scored boards)",
    );
    Ok((
        standings,
        RoomPairings::Team(PairingsTable {
            schema_version: SCHEMA_VERSION,
            title: m.tournament_name.clone(),
            metadata: m.clone(),
            rounds,
            warnings: vec![],
        }),
        scoring_basis,
        team_board_map,
    ))
}

fn event_kind(r: &ChessComRoom, ix: &IdentityIndex) -> EventKind {
    match room_format_class(r, ix) {
        RoomFormatClass::SupportedTeam
        | RoomFormatClass::NonRankingTeam
        | RoomFormatClass::UnsupportedTeam => EventKind::Team,
        RoomFormatClass::SupportedIndividual
        | RoomFormatClass::NonRankingIndividual
        | RoomFormatClass::UnsupportedIndividual
        | RoomFormatClass::UnsupportedConflicting => EventKind::Player,
    }
}
/// Derive only standings and pairings from a typed projection. This avoids
/// allocating an additional roster/schedule when a consumer does not need them.
pub fn derive_chesscom_room_core(
    room: &ChessComRoom,
    limits: &RoomLimits,
) -> Result<DerivedRoomCore, PlyResultsError> {
    derive_parts(room, limits, false, true).map(|(core, _)| core)
}
/// Derive standings, starting list, pairings and schedules from typed room facts.
/// Result is always provisional and never an official ranking.
pub fn derive_chesscom_room(
    room: &ChessComRoom,
    limits: &RoomLimits,
) -> Result<DerivedRoomTables, PlyResultsError> {
    let (core, supplementary) = derive_parts(room, limits, true, true)?;
    let (starting_list, schedule) =
        supplementary.ok_or_else(|| invalid("missing_derived_schedule"))?;
    Ok(DerivedRoomTables {
        schema_version: core.schema_version,
        derivation: core.derivation,
        standings: core.standings,
        pairings: core.pairings,
        warnings: core.warnings,
        starting_list,
        schedule,
    })
}
pub(crate) type Supplementary = (StartingListTable, RoundScheduleTable);
struct DeriveOptions<'a> {
    include_supplementary: bool,
    include_pairings: bool,
    include_identity_map: bool,
    kind_override: Option<EventKind>,
    completion_guard: Option<&'a CompletionGuard>,
    stable_affiliations: Option<&'a StableTeamAffiliations>,
    identities: Option<IdentityIndex>,
    game_identity_scope: RoomGameIdentityScope,
}
pub(crate) fn derive_parts(
    room: &ChessComRoom,
    limits: &RoomLimits,
    include_supplementary: bool,
    include_pairings: bool,
) -> Result<(DerivedRoomCore, Option<Supplementary>), PlyResultsError> {
    derive_parts_with_options(
        room,
        limits,
        DeriveOptions {
            include_supplementary,
            include_pairings,
            include_identity_map: false,
            kind_override: None,
            completion_guard: None,
            stable_affiliations: None,
            identities: None,
            game_identity_scope: RoomGameIdentityScope::Room,
        },
    )
    .map(|(core, supp, _)| (core, supp))
}
pub(crate) fn derive_parts_with_identities(
    room: &ChessComRoom,
    limits: &RoomLimits,
    include_supplementary: bool,
    include_pairings: bool,
) -> Result<(DerivedRoomCore, Option<Supplementary>, RoomIdentityMap), PlyResultsError> {
    derive_parts_with_options(
        room,
        limits,
        DeriveOptions {
            include_supplementary,
            include_pairings,
            include_identity_map: true,
            kind_override: None,
            completion_guard: None,
            stable_affiliations: None,
            identities: None,
            game_identity_scope: RoomGameIdentityScope::Room,
        },
    )
}
fn derive_parts_with_options(
    room: &ChessComRoom,
    limits: &RoomLimits,
    options: DeriveOptions<'_>,
) -> Result<(DerivedRoomCore, Option<Supplementary>, RoomIdentityMap), PlyResultsError> {
    let DeriveOptions {
        include_supplementary,
        include_pairings,
        include_identity_map,
        kind_override,
        completion_guard,
        stable_affiliations,
        identities,
        game_identity_scope,
    } = options;
    validate(room, limits)?;
    let mut warnings = vec![];
    if room.complete != Some(true) {
        warn(
            &mut warnings,
            "partial_scope",
            "Completeness of the provided room is not verified.",
        );
    }
    let identities = match identities {
        Some(index) => index,
        None => IdentityIndex::create(room, limits.max_players)?,
    };
    if identities.players.len() > limits.max_players {
        return Err(limit_error());
    }
    // Multiple identities may intentionally have identical display names.
    let mut names = BTreeSet::new();
    if identities
        .players
        .iter()
        .any(|p| !names.insert(key(&display(p))))
    {
        warn(
            &mut warnings,
            "duplicate_display_name",
            "Distinct participant identities share a display name; they remain separate.",
        );
    }
    let groups = round_groups(room, limits, &mut warnings, game_identity_scope)?;
    let m = meta(room);
    let mut format_class = room_format_class(room, &identities);
    let kind = kind_override.unwrap_or_else(|| event_kind(room, &identities));
    // Standard chess game results are not arbitrary tournament scoring
    // systems. An explicit unsupported scoring contract cannot produce ranks.
    if format_class == RoomFormatClass::SupportedIndividual
        && let Some(rule) = trimmed(room.scoring.as_deref())
    {
        let parts: Option<Vec<u64>> = rule.split('-').map(parse_score_quarter).collect();
        if !parts
            .as_deref()
            .is_some_and(|v| v == [4, 2] || v == [4, 2, 0])
        {
            warn(
                &mut warnings,
                "unsupported_individual_scoring",
                "Explicit individual scoring is not supported; only observed standard game points are available, ranks withheld.",
            );
            format_class = RoomFormatClass::UnsupportedIndividual;
        }
    }
    let mut override_applied = false;
    let standings_players: Vec<Option<usize>>;
    let mut individual_games: PairingGameIdMap = vec![];
    let mut team_board_games: Vec<Vec<Vec<GameSideRef>>> = vec![];
    let (standings, pairings, scoring_basis) = match kind {
        EventKind::Team => {
            let (s, p, basis, tmap) = team(
                room,
                &identities,
                &groups,
                &m,
                &mut warnings,
                TeamProjection {
                    include_pairings,
                    include_identity_map,
                    completion_guard,
                    stable_affiliations,
                },
                format_class,
            )?;
            standings_players = if include_identity_map {
                vec![None; s.rows.len()]
            } else {
                vec![]
            };
            team_board_games = tmap;
            (s, p, basis)
        }
        EventKind::Player => {
            let (s, p, ov, s_ids, imap) = individual(
                room,
                &identities,
                &groups,
                &m,
                &mut warnings,
                IndividualProjection {
                    include_pairings,
                    include_identity_map,
                },
                format_class,
            )?;
            override_applied = ov;
            standings_players = s_ids;
            individual_games = imap;
            (s, p, "assumed standard chess game scoring 1-½-0".into())
        }
    };
    let mut starting_list_players: Vec<Option<usize>> = vec![];
    let supplementary = include_supplementary.then(|| {
        let (starting_list, sl_ids) = roster(&m, kind, &standings.rows, &standings_players);
        starting_list_players = sl_ids;
        let schedule = RoundScheduleTable {
            schema_version: SCHEMA_VERSION,
            title: m.tournament_name.clone(),
            metadata: m,
            entries: groups
                .iter()
                .map(|g| RoundScheduleEntry {
                    round: g.number.clone(),
                    label: g.label.clone(),
                    date: round_date(g),
                    time: round_time(g),
                })
                .collect(),
            warnings: vec![],
        };
        (starting_list, schedule)
    });
    let standings_supported = format_class.standings_supported();
    let derivation = RoomDerivationInfo {
        authoritative: false,
        complete_scope: room.complete == Some(true),
        ranking_basis: match kind {
            EventKind::Player if !standings_supported => {
                "observed game scores only; standings withheld for unsupported or non-ranking event type"
            }
            EventKind::Player if override_applied => {
                "observed game points; tiebreaks ordered by provider tiebreaksOverride; provisional"
            }
            EventKind::Player => "observed points, derived Sonneborn-Berger and wins; provisional",
            EventKind::Team if !standings_supported => {
                "observed board points only; team standings and match points withheld for unsupported or non-ranking event type"
            }
            EventKind::Team => "completed-match points and observed board points; provisional",
        }
        .into(),
        scoring_basis,
        format: room.format.clone(),
        website: clean_website(room.website.as_deref())
            .or_else(|| clean_website(room.official_url.as_deref())),
        fide_rated: room.fide_rated,
        start_ms: timestamp(
            room.start_time.or(room.start_date),
            room.start_at.as_deref(),
        ),
        end_ms: timestamp(room.end_time.or(room.end_date), room.end_at.as_deref()),
    };
    let id_map = RoomIdentityMap {
        players: if include_identity_map {
            identities.players
        } else {
            vec![]
        },
        standings_players,
        starting_list_players,
        individual_games,
        team_board_games,
        standings_supported,
    };
    Ok((
        DerivedRoomCore {
            schema_version: SCHEMA_VERSION,
            derivation,
            standings,
            pairings,
            warnings,
        },
        supplementary,
        id_map,
    ))
}

/// Decode a bounded JSON room, then derive the complete set of tables.
#[cfg(feature = "room-json")]
pub fn derive_chesscom_room_json(
    bytes: &[u8],
    limits: &RoomLimits,
) -> Result<DerivedRoomTables, PlyResultsError> {
    derive_chesscom_room(&decode_room_json(bytes, limits)?, limits)
}
/// Decode a bounded JSON room, then derive only standings and pairings.
#[cfg(feature = "room-json")]
pub fn derive_chesscom_room_core_json(
    bytes: &[u8],
    limits: &RoomLimits,
) -> Result<DerivedRoomCore, PlyResultsError> {
    derive_chesscom_room_core(&decode_room_json(bytes, limits)?, limits)
}
/// Decode only the minimal reusable projection, ignoring moves and unrelated fields.
#[cfg(feature = "room-json")]
pub fn parse_room_json(bytes: &[u8], limits: &RoomLimits) -> Result<ChessComRoom, PlyResultsError> {
    let room = decode_room_json(bytes, limits)?;
    validate(&room, limits)?;
    Ok(room)
}
#[cfg(feature = "room-json")]
pub(crate) fn decode_room_json(
    bytes: &[u8],
    limits: &RoomLimits,
) -> Result<ChessComRoom, PlyResultsError> {
    if bytes.len() > limits.max_json_bytes {
        return Err(limit_error());
    }
    #[derive(Deserialize)]
    struct EnvelopeProbe {
        #[serde(default)]
        room: Option<serde::de::IgnoredAny>,
    }
    #[derive(Deserialize)]
    struct Envelope {
        room: ChessComRoom,
        games: Option<Vec<ChessComRoomGame>>,
        players: Option<Vec<ChessComPlayer>>,
        rounds: Option<Vec<ChessComRound>>,
    }
    let probe: EnvelopeProbe =
        serde_json::from_slice(bytes).map_err(|_| invalid("invalid_room_json"))?;
    let room = if probe.room.is_some() {
        let mut envelope: Envelope =
            serde_json::from_slice(bytes).map_err(|_| invalid("invalid_room_projection"))?;
        macro_rules! overlay {
            ($field:ident) => {
                if let Some(v) = envelope.$field {
                    if !envelope.room.$field.is_empty() && envelope.room.$field != v {
                        return Err(invalid("conflicting_room_envelope"));
                    }
                    envelope.room.$field = v;
                }
            };
        }
        overlay!(games);
        overlay!(players);
        overlay!(rounds);
        envelope.room
    } else {
        serde_json::from_slice(bytes).map_err(|_| invalid("invalid_room_projection"))?
    };
    Ok(room)
}

#[path = "room_partial.rs"]
mod partial;
pub use partial::{
    PartialRoomObservation, QuarantinedRoomGame, RoomConflict, derive_partial_chesscom_room,
    derive_partial_chesscom_room_with_scope,
};

#[cfg(feature = "room-json")]
pub use partial::{
    derive_partial_chesscom_room_json, derive_partial_chesscom_room_json_with_scope,
};
