//! Provider-neutral tournament facts. The Chess-results adapter projects already
//! parsed sheets; it never reinterprets XLSX bytes or guesses identities.
use crate::{
    BoardColor, ChessResultsRef, EventKind, PairingStatus, ParseLimits, ParseWarning, ParsedSheet,
    PlyResultsError, SheetMetadata, TableKind, TimeControl, normalize_time_control,
};
use serde::{Deserialize, Serialize};

/// Independent version of the canonical snapshot wire contract.
pub const TOURNAMENT_SCHEMA_VERSION: u32 = 2;

/// Source knowledge, distinct from explicit zero or empty text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "value", rename_all = "snake_case")]
pub enum Fact<T> {
    /// No source assertion.
    #[default]
    Missing,
    /// Source explicitly encodes uncertainty, or normalization is unsupported.
    Unknown,
    /// Source semantics establish that this fact does not apply.
    NotApplicable,
    /// Published or derived value, according to snapshot/record provenance.
    Value(T),
}
impl<T> Fact<T> {
    /// Whether the source does not assert this field. On the JSON wire, omitted
    /// scalar facts have exactly this meaning. Array positions remain explicit.
    pub const fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }
}
impl<T> From<Option<T>> for Fact<T> {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Missing, Self::Value)
    }
}

/// Provider identity namespace. A variant does not imply that its parser is shipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TournamentProvider {
    /// Official Chess-results XLSX.
    ChessResults,
    /// Chess.com caller-supplied broadcast room envelope.
    ChessCom,
    /// Lichess broadcast (future).
    Lichess,
    /// FIDE tournament report file (future).
    FideTrf,
    /// Swiss-Manager tournament file (future).
    SwissManager,
}

/// Nature of a fact; publication does not imply finality or complete event coverage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Authority {
    /// Provider-published official table fact.
    OfficialPublished,
    /// Provider-reported fact, not independently established official.
    SourceReported,
    /// Computed, provisional fact, never an official ranking.
    DerivedProvisional,
}

/// Scope completeness of the supplied snapshot, not the tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    /// Source did not establish completeness.
    Unknown,
    /// Source established a partial view.
    Partial,
    /// Source explicitly established complete declared scope.
    Complete,
}

/// Optional caller-supplied reference and revision evidence. No network is used.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChessResultsContext {
    /// Opt into retaining the complete original parsed provider DTO; default false.
    pub retain_provider_details: bool,
    /// Known official export reference; omitted for unassociated local files.
    pub reference: Option<ChessResultsRef>,
    /// Caller-supplied immutable revision token; not inferred from timestamps.
    pub revision: Option<String>,
    /// Caller-observed timestamp, preserved verbatim rather than invented.
    pub observed_at: Option<String>,
}

/// Common revision and scope evidence for a normalized view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceEvidence {
    /// Caller-provided source export view reference, when applicable.
    pub chess_results_reference: Option<ChessResultsRef>,
    /// Provider admission status, separate from snapshot authority.
    pub support: SupportLevel,
    /// Input contract accepted by the parser, not how this particular input was acquired.
    #[serde(default)]
    pub input_contract: ProviderInputContract,
    /// Provider namespace.
    pub provider: TournamentProvider,
    /// Source-scoped event ID; Chess-results tournament ID also scopes the section.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub event_id: Fact<String>,
    /// Optional explicitly identified section; never inferred from a title.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub section_id: Fact<String>,
    /// Explicit provider or caller revision identity.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub revision: Fact<String>,
    /// Observation time as supplied, distinct from event schedule time.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub observed_at: Fact<String>,
    /// Published update label, preserved as text.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub published_update: Fact<String>,
    /// How facts were obtained, not an assertion of finality.
    pub authority: Authority,
    /// Coverage of the declared source view.
    pub coverage: Coverage,
}

/// Participant type. Team and player identifiers are disjoint.
pub type ParticipantKind = EventKind;

/// Provider identifier namespace, distinct from identity scope and display labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityNamespace {
    /// Chess-results event-specific starting number.
    ChessResultsStartNumber,
    /// Chess.com account username as supplied.
    ChessComUsername,
    /// Chess.com Events API numeric player identifier as supplied.
    ChessComPlayerId,
    /// Lichess account identifier (future).
    LichessUser,
    /// TRF local participant seed (future).
    FideTrfSeed,
    /// Swiss-Manager event-specific identifier (future).
    SwissManagerStartNumber,
}

/// Provider-assigned identity claim. It is not a globally resolved person ID.
/// The enclosing source event and section scope start-number claims.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Participant {
    /// Published team affiliation label (not an identity merge).
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub team_name: Fact<String>,
    /// Player or team.
    pub kind: ParticipantKind,
    /// Published display label, never used alone as identity.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub name: Fact<String>,
    /// Provider-local identifier (e.g. start number). Kept as a string.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub provider_id: Fact<String>,
    /// Namespace of provider identifier, independent of another provider's IDs.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub id_namespace: Fact<IdentityNamespace>,
    /// Published FIDE ID claim; does not authorize automatic merge.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub fide_id: Fact<String>,
    /// Published title.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub title: Fact<String>,
    /// Published rating text; zero stays explicit; missing is not zero.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub rating: Fact<String>,
    /// Published federation.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub federation: Fact<String>,
    /// Published club or city.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub club_or_city: Fact<String>,
}

/// Date/time evidence; preserve raw text, never assume timezone or date order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleTime {
    /// Full source timestamp, when supplied; distinct from local date/time.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub timestamp: Fact<String>,
    /// Scheduled end timestamp when explicitly supplied.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub end_timestamp: Fact<String>,
    /// Published date field or label.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub date: Fact<String>,
    /// Published local time or timestamp field.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub time: Fact<String>,
    /// Timezone only when explicitly established.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub timezone: Fact<String>,
}

/// Explicit source round state; absence does not imply completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundStatus {
    /// Source marks round finished.
    Finished,
    /// Source marks round not finished, not necessarily started.
    NotFinished,
    /// Explicit scheduled round.
    Scheduled,
    /// Explicit live round.
    Live,
    /// Explicit cancelled round.
    Cancelled,
    /// Explicit postponed round.
    Postponed,
}
/// Round metadata shared by schedules, games, team matches, and history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Round {
    /// Stable provider round ID when explicitly supplied; distinct from displayed number.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub provider_id: Fact<String>,
    /// Alternative source identifier/slug when available; not a display-name join.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub alternate_id: Fact<String>,
    /// Zero-based source-order occurrence within this view, not invented round number.
    pub order: usize,
    /// Raw provider identifier/number (may be nonnumeric).
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub identifier: Fact<String>,
    /// Published label.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub label: Fact<String>,
    /// Schedule; local values are not silently converted to UTC.
    pub scheduled: ScheduleTime,
    /// Published state, if known; not inferred from absence of results.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub status: Fact<RoundStatus>,
}

/// Exact decimal representation without floating-point or JS integer narrowing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExactDecimal {
    /// Signed base-10 coefficient as a string.
    pub coefficient: String,
    /// Number of digits after the decimal point; preserves published precision.
    pub scale: u32,
}
/// Raw published numeric/column text plus conservative exact decimal normalization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreText {
    /// Raw source text, including trailing decimal zeroes and locale punctuation.
    pub raw: String,
    /// Decimal only for unambiguous signed decimal or standard half-point notation.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub decimal: Fact<ExactDecimal>,
}
impl ScoreText {
    /// Preserve text and normalize recognized exact decimal/half-point forms only.
    pub fn new(raw: String) -> Self {
        let value = raw.trim();
        let (negative, value) = value
            .strip_prefix('-')
            .map_or((false, value), |x| (true, x));
        let value = if negative {
            value
        } else {
            value.strip_prefix('+').unwrap_or(value)
        };
        let decimal = if let Some(whole) = value.strip_suffix('½') {
            if whole.bytes().all(|b| b.is_ascii_digit()) {
                Some((format!("{whole}5"), 1))
            } else {
                None
            }
        } else if value == "1/2" {
            Some(("5".to_owned(), 1))
        } else if let Some((whole, fraction)) = value.split_once('.') {
            if !whole.is_empty()
                && !fraction.is_empty()
                && whole.bytes().all(|b| b.is_ascii_digit())
                && fraction.bytes().all(|b| b.is_ascii_digit())
            {
                u32::try_from(fraction.len())
                    .ok()
                    .map(|scale| (format!("{whole}{fraction}"), scale))
            } else {
                None
            }
        } else if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
            Some((value.to_owned(), 0))
        } else {
            None
        };
        let decimal = decimal.map_or(Fact::Unknown, |(digits, scale)| {
            let digits = digits.trim_start_matches('0');
            let coefficient = if digits.is_empty() {
                "0".to_owned()
            } else if negative {
                format!("-{digits}")
            } else {
                digits.to_owned()
            };
            Fact::Value(ExactDecimal { coefficient, scale })
        });
        Self { raw, decimal }
    }
}

/// Canonical pairing state. Future providers may expose additional explicit states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    /// Explicit played result, possibly with an unknown lexical outcome.
    Played,
    /// Game not completed.
    Unplayed,
    /// Explicit live state.
    Live,
    /// Explicit bye.
    Bye,
    /// Explicitly not paired; no game score.
    Unpaired,
    /// Non-played awarded score, not a played outcome.
    Awarded,
    /// Forfeit; not a played board result.
    Forfeit,
    /// Explicit withdrawn participant.
    Withdrawn,
    /// Explicit cancellation.
    Cancelled,
    /// Explicit postponed pairing.
    Postponed,
    /// State unknown.
    Unknown,
}
impl From<PairingStatus> for GameStatus {
    fn from(status: PairingStatus) -> Self {
        match status {
            PairingStatus::Played => Self::Played,
            PairingStatus::Unplayed => Self::Unplayed,
            PairingStatus::Bye => Self::Bye,
            PairingStatus::Unpaired => Self::Unpaired,
            PairingStatus::Awarded => Self::Awarded,
            PairingStatus::Unknown => Self::Unknown,
            PairingStatus::Forfeit => Self::Forfeit,
        }
    }
}

/// Chess outcome where the published result unambiguously supports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameOutcome {
    /// White win.
    WhiteWin,
    /// Black win.
    BlackWin,
    /// Draw.
    Draw,
}

/// A participant occurrence in a pairing; absent opponent is not an invented player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Side {
    /// Original source label when distinct from normalized participant display.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub raw_label: Fact<String>,
    /// Participant or explicit missing/unknown/not-applicable state.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub participant: Fact<Participant>,
    /// Board color; team match sides themselves have no chess color.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub color: Fact<BoardColor>,
    /// Published cumulative points at source-defined phase, not score of this game.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub points: Fact<ScoreText>,
}

/// Game facts with source ordering. History-only games may have unknown white/black side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    /// Provider-assigned game ID, when published. Never inferred from display names.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub provider_id: Fact<String>,
    /// Published board identifier, if any; never synthesized.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub board: Fact<String>,
    /// First source side (white for normal individual pairings; subject for history).
    pub first: Side,
    /// Second source side (black for normal individual pairings; opponent for history).
    pub second: Side,
    /// Pairing state as identified by the authoritative provider parser.
    pub status: GameStatus,
    /// Raw lexical result, not necessarily a legal played game outcome.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub result: Fact<String>,
    /// Absolute chess outcome when known; no invented score for forfeit/bye.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub outcome: Fact<GameOutcome>,
}

/// Team match, including any observed board games, not necessarily complete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMatch {
    /// Published match/table number.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub table: Fact<String>,
    /// Home/first team.
    pub first: Side,
    /// Away/second team.
    pub second: Side,
    /// First team match points at source-defined phase.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub first_match_points: Fact<ScoreText>,
    /// Second team match points at source-defined phase.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub second_match_points: Fact<ScoreText>,
    /// Raw published team score; match and game points remain distinct.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub result: Fact<String>,
    /// Pairing state.
    pub status: GameStatus,
    /// Board games in published order.
    pub games: Vec<Game>,
    /// Board coverage not inferred from count alone.
    pub board_coverage: Coverage,
}

/// Tie-break and other standing column descriptors retain ordering and source meaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandingColumn {
    /// Stable semantic or source-local key.
    pub key: String,
    /// Original visible label.
    pub label: String,
    /// Published definition where available.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub meaning: Fact<String>,
}

/// Standing occurrence; provider order and shared rank are authoritative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    /// Participant occurrence.
    pub participant: Participant,
    /// Published rank; no inferred ranks.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub rank: Fact<String>,
    /// Rank explicitly shared or forward-filled by the source parser.
    pub rank_shared: bool,
    /// Published match points, distinct from game points.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub match_points: Fact<ScoreText>,
    /// Published game points.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub game_points: Fact<ScoreText>,
    /// Values aligned in source column order, including unknown columns.
    pub values: Vec<Fact<ScoreText>>,
}

/// Starting-list occurrence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartingEntry {
    /// Participant occurrence.
    pub participant: Participant,
    /// Extra values aligned with published column descriptors.
    pub values: Vec<Fact<ScoreText>>,
}

/// Pairings in one round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundPairings {
    /// Round identity, order, schedule and state.
    pub round: Round,
    /// Individual games; team matches keep their games nested only.
    pub games: Vec<Game>,
    /// Team matches.
    pub matches: Vec<TeamMatch>,
}

/// Player history row, using the same round and game facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Round metadata.
    pub round: Round,
    /// History subject versus opponent; first side is not assumed to be White.
    pub game: Game,
}

/// Canonical partial tournament view, avoiding invented global complete event graphs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TournamentView {
    /// Standings in published order.
    Standings {
        /// Player or team standings.
        participant_kind: ParticipantKind,
        /// Ordered value descriptors.
        columns: Vec<StandingColumn>,
        /// Published rows.
        rows: Vec<Standing>,
        /// Published definition of match points.
        match_points_meaning: Fact<String>,
        /// Published definition of game points.
        game_points_meaning: Fact<String>,
    },
    /// Starting lists in published order.
    StartingList {
        /// Participant kind.
        participant_kind: ParticipantKind,
        /// Ordered value descriptors.
        columns: Vec<StandingColumn>,
        /// Published rows.
        rows: Vec<StartingEntry>,
    },
    /// Individual or team pairings.
    Pairings {
        /// Participant kind.
        participant_kind: ParticipantKind,
        /// Ordered rounds.
        rounds: Vec<RoundPairings>,
    },
    /// Round schedule.
    Schedule {
        /// Ordered rounds.
        rounds: Vec<Round>,
    },
    /// Player history; subject name is not a globally resolved person.
    PlayerHistory {
        /// Subject occurrence.
        subject: Participant,
        /// Ordered history rows.
        entries: Vec<HistoryEntry>,
    },
}

/// Optional provider-specific representation, retained for loss visibility and exact
/// legacy round-trip. Future adapters can use distinct typed extensions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum ProviderDetails {
    /// Exact original parsed Chess-results table (not raw workbook bytes).
    ChessResults {
        /// Exact parsed sheet.
        sheet: ParsedSheet,
        /// Caller-supplied export reference including view, language and round selector.
        reference: Option<ChessResultsRef>,
    },
    /// Exact derived room table; never synonymous with published official data.
    ChessComDerived {
        /// Derived table projection.
        sheet: ParsedSheet,
    },
}

/// One immutable view of tournament facts. Multiple views are not implicitly merged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TournamentSnapshot {
    /// Explicit notice when provider-specific supplementary representation is omitted.
    pub omitted_provider_detail: bool,
    /// Canonical schema version, independent of legacy DTO schema version.
    #[serde(deserialize_with = "read_tournament_schema_version")]
    pub schema_version: u32,
    /// Source identity, coverage, and authority.
    pub source: SourceEvidence,
    /// Published heading.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub title: Fact<String>,
    /// Canonical published metadata and unrecognized metadata labels.
    pub metadata: SheetMetadata,
    /// Typed duration metadata; original source text remains in metadata.time_control.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub time_control: Fact<TimeControl>,
    /// Provider-neutral facts for this view.
    pub view: TournamentView,
    /// Explicit original source representation; no discarded legacy fields.
    pub provider_details: Option<ProviderDetails>,
    /// Original parser diagnostics.
    pub warnings: Vec<ParseWarning>,
}

// V1 and V2 share all canonical chess facts. V1 lacks the new provenance
// metadata, which is restored as unknown/unspecified by serde defaults.
// Normalize the version on read so reserialization never emits V2 labels
// while advertising V1's incompatible wire schema.
fn read_tournament_schema_version<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<u32, D::Error> {
    match u32::deserialize(deserializer)? {
        1 | TOURNAMENT_SCHEMA_VERSION => Ok(TOURNAMENT_SCHEMA_VERSION),
        other => Err(serde::de::Error::custom(format_args!(
            "unsupported canonical tournament schema version {other}"
        ))),
    }
}

fn fact(value: &Option<String>) -> Fact<String> {
    value.clone().into()
}
fn text(s: &str) -> Fact<String> {
    Fact::Value(s.to_owned())
}
fn optional_text(s: &str) -> Fact<String> {
    if s.is_empty() { Fact::Missing } else { text(s) }
}
fn color(c: BoardColor) -> Fact<BoardColor> {
    if c == BoardColor::Unknown {
        Fact::Unknown
    } else {
        Fact::Value(c)
    }
}
fn participant(kind: EventKind, name: Fact<String>, id: Fact<String>, scoped: bool) -> Participant {
    let namespace = if scoped && matches!(id, Fact::Value(_)) {
        Fact::Value(IdentityNamespace::ChessResultsStartNumber)
    } else {
        Fact::Missing
    };
    Participant {
        team_name: Fact::Missing,
        kind,
        name,
        provider_id: id,
        id_namespace: namespace,
        fide_id: Fact::Missing,
        title: Fact::Missing,
        rating: Fact::Missing,
        federation: Fact::Missing,
        club_or_city: Fact::Missing,
    }
}
fn side(p: Participant, color: Fact<BoardColor>, points: Fact<ScoreText>) -> Side {
    Side {
        raw_label: Fact::Missing,
        participant: Fact::Value(p),
        color,
        points,
    }
}
fn absent_side(status: PairingStatus, color: Fact<BoardColor>) -> Side {
    Side {
        raw_label: Fact::Missing,
        participant: if matches!(status, PairingStatus::Bye | PairingStatus::Unpaired) {
            Fact::NotApplicable
        } else {
            Fact::Missing
        },
        color,
        points: Fact::Missing,
    }
}
fn outcome(
    status: PairingStatus,
    result: &Option<String>,
    first_color: Fact<BoardColor>,
) -> Fact<GameOutcome> {
    if matches!(
        status,
        PairingStatus::Bye
            | PairingStatus::Unpaired
            | PairingStatus::Awarded
            | PairingStatus::Forfeit
    ) {
        return Fact::NotApplicable;
    }
    if matches!(status, PairingStatus::Unplayed | PairingStatus::Unknown) {
        return Fact::Missing;
    }
    let Some(result) = result else {
        return Fact::Missing;
    };
    // Only recognize unambiguous conventional result tokens. Preserve all other raw
    // strings without scoring them, including locale-dependent or unsupported forms.
    let result = result.trim();
    let Some((a, b)) = result.split_once('-').or_else(|| result.split_once(':')) else {
        return Fact::Unknown;
    };
    let (a, b) = (a.trim(), b.trim());
    let draw = |s: &str| matches!(s, "½" | "0.5" | "0,5" | "1/2");
    if draw(a) && draw(b) {
        return Fact::Value(GameOutcome::Draw);
    }
    let first_wins = match (a, b) {
        ("1", "0") => true,
        ("0", "1") => false,
        _ => return Fact::Unknown,
    };
    match first_color {
        Fact::Value(BoardColor::White) => Fact::Value(if first_wins {
            GameOutcome::WhiteWin
        } else {
            GameOutcome::BlackWin
        }),
        Fact::Value(BoardColor::Black) => Fact::Value(if first_wins {
            GameOutcome::BlackWin
        } else {
            GameOutcome::WhiteWin
        }),
        _ => Fact::Unknown,
    }
}
fn round(
    order: usize,
    identifier: &Option<String>,
    label: &Option<String>,
    date: &Option<String>,
    time: &Option<String>,
) -> Round {
    Round {
        provider_id: Fact::Missing,
        alternate_id: Fact::Missing,
        order,
        identifier: fact(identifier),
        label: fact(label),
        scheduled: ScheduleTime {
            timestamp: Fact::Missing,
            end_timestamp: Fact::Missing,
            date: fact(date),
            time: fact(time),
            timezone: Fact::Missing,
        },
        status: Fact::Missing,
    }
}
fn owned_optional_text(s: String) -> Fact<String> {
    if s.is_empty() {
        Fact::Missing
    } else {
        Fact::Value(s)
    }
}
fn owned_round(
    order: usize,
    identifier: Option<String>,
    label: Option<String>,
    date: Option<String>,
    time: Option<String>,
) -> Round {
    Round {
        provider_id: Fact::Missing,
        alternate_id: Fact::Missing,
        order,
        identifier: identifier.into(),
        label: label.into(),
        scheduled: ScheduleTime {
            timestamp: Fact::Missing,
            end_timestamp: Fact::Missing,
            date: date.into(),
            time: time.into(),
            timezone: Fact::Missing,
        },
        status: Fact::Missing,
    }
}
fn columns(xs: Vec<crate::StandingsColumn>) -> Vec<StandingColumn> {
    xs.into_iter()
        .map(|x| StandingColumn {
            key: x.key,
            label: x.label,
            meaning: x.meaning.into(),
        })
        .collect()
}
fn score(value: Option<String>) -> Fact<ScoreText> {
    value.map(ScoreText::new).into()
}
fn values(xs: Vec<Option<String>>) -> Vec<Fact<ScoreText>> {
    xs.into_iter().map(score).collect()
}

/// Parse caller-supplied official Chess-results XLSX into a canonical snapshot.
/// Uses the same bounded provider parser as the legacy API; no network or second grammar.
pub fn parse_tournament_xlsx(
    bytes: &[u8],
    kind: Option<TableKind>,
    context: &ChessResultsContext,
    limits: &ParseLimits,
) -> Result<TournamentSnapshot, PlyResultsError> {
    validate_context(context, limits)?;
    let parsed = match kind {
        Some(k) => crate::parse_xlsx_as_with_limits(bytes, k, limits)?,
        None => crate::parse_xlsx_auto_with_limits(bytes, limits)?,
    };
    project_sheet(parsed, context)
}

/// Canonical merged team and board pairing output, including all merge diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergedTournamentPairings {
    /// Canonical team view after the existing provider merge.
    pub snapshot: TournamentSnapshot,
    /// Exact provider merge diagnostics; ambiguity is never silently guessed.
    pub report: crate::MergeReport,
}
/// Parse and merge team and board sheets once each using the existing parser and
/// validated merge. No intermediate JavaScript/JSON projection.
pub fn parse_tournament_team_pairings_with_boards(
    team: &[u8],
    boards: &[u8],
    context: &ChessResultsContext,
    limits: &ParseLimits,
) -> Result<MergedTournamentPairings, PlyResultsError> {
    validate_context(context, limits)?;
    let mut t = crate::parse_xlsx_team_pairings_with_limits(team, limits)?;
    let b = crate::parse_xlsx_board_pairings_with_limits(boards, limits)?;
    let report = crate::merge_pairings_with_boards(&mut t, &b);
    let snapshot = project_sheet(ParsedSheet::TeamPairings(t), context)?;
    Ok(MergedTournamentPairings { snapshot, report })
}

fn validate_context(
    context: &ChessResultsContext,
    limits: &ParseLimits,
) -> Result<(), PlyResultsError> {
    limits.validate()?;
    for s in [&context.revision, &context.observed_at] {
        if s.as_ref().is_some_and(|x| x.len() > limits.max_cell_bytes) {
            return Err(PlyResultsError::resource_limit(
                "snapshot context exceeds cell text budget",
                "snapshot_context_limit",
            ));
        }
    }
    if let Some(r) = &context.reference {
        if r.tnr.len() > limits.max_cell_bytes {
            return Err(PlyResultsError::resource_limit(
                "event identifier exceeds cell text budget",
                "snapshot_context_limit",
            ));
        }
        crate::build_chess_results_export_url(r)?;
    }
    Ok(())
}

fn project_sheet(
    parsed: ParsedSheet,
    context: &ChessResultsContext,
) -> Result<TournamentSnapshot, PlyResultsError> {
    if let Some(r) = &context.reference {
        let matches = match &parsed {
            ParsedSheet::Standings(_) => matches!(r.art, 0 | 1),
            ParsedSheet::StartingList(_) => r.art == 0,
            ParsedSheet::TeamPairings(_) | ParsedSheet::IndividualPairings(_) => r.art == 2,
            ParsedSheet::BoardPairings(_) => r.art == 3,
            ParsedSheet::RoundSchedule(_) => r.art == 14,
            ParsedSheet::PlayerHistory(_) => r.art == 9,
        };
        if !matches {
            return Err(PlyResultsError::invalid_input(
                "source view does not match parsed table",
                "snapshot_view_mismatch",
            ));
        }
    }
    let scoped = context.reference.is_some();
    let provider_details = context
        .retain_provider_details
        .then(|| ProviderDetails::ChessResults {
            sheet: parsed.clone(),
            reference: context.reference.clone(),
        });
    let (title, metadata, warnings, view) = match parsed {
        ParsedSheet::Standings(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::Standings {
                participant_kind: t.kind,
                columns: columns(t.columns),
                rows: t
                    .rows
                    .into_iter()
                    .map(|r| {
                        let mut p =
                            participant(t.kind, Fact::Value(r.name), r.start_no.into(), scoped);
                        p.title = r.title.into();
                        p.rating = r.rating.into();
                        p.fide_id = r.fide_id.into();
                        p.federation = r.federation.into();
                        p.club_or_city = r.club_or_city.into();
                        Standing {
                            participant: p,
                            rank: r.rank.into(),
                            rank_shared: r.rank_shared,
                            match_points: score(r.match_points),
                            game_points: score(r.game_points),
                            values: values(r.values),
                        }
                    })
                    .collect(),
                match_points_meaning: t.match_points_meaning.into(),
                game_points_meaning: t.game_points_meaning.into(),
            },
        ),
        ParsedSheet::StartingList(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::StartingList {
                participant_kind: t.kind,
                columns: columns(t.columns),
                rows: t
                    .rows
                    .into_iter()
                    .map(|r| {
                        let mut p =
                            participant(t.kind, Fact::Value(r.name), r.start_no.into(), scoped);
                        p.title = r.title.into();
                        p.rating = r.rating.into();
                        p.fide_id = r.fide_id.into();
                        p.federation = r.federation.into();
                        p.club_or_city = r.club_or_city.into();
                        StartingEntry {
                            participant: p,
                            values: values(r.values),
                        }
                    })
                    .collect(),
            },
        ),
        ParsedSheet::TeamPairings(t) | ParsedSheet::BoardPairings(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::Pairings {
                participant_kind: EventKind::Team,
                rounds: t
                    .rounds
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| RoundPairings {
                        round: owned_round(i, r.round, r.label, r.date, r.time),
                        games: vec![],
                        matches: r
                            .rows
                            .into_iter()
                            .map(|m| {
                                let mut f = participant(
                                    EventKind::Team,
                                    Fact::Value(m.white_team),
                                    m.white_start_no.into(),
                                    scoped,
                                );
                                f.federation = m.white_federation.into();
                                let mut s = participant(
                                    EventKind::Team,
                                    Fact::Value(m.black_team),
                                    m.black_start_no.into(),
                                    scoped,
                                );
                                s.federation = m.black_federation.into();
                                TeamMatch {
                                    table: owned_optional_text(m.board),
                                    first: Side {
                                        raw_label: Fact::Value(m.white_team_raw),
                                        ..side(f, Fact::NotApplicable, score(m.white_pts))
                                    },
                                    second: if matches!(
                                        m.status,
                                        PairingStatus::Bye
                                            | PairingStatus::Unpaired
                                            | PairingStatus::Unknown
                                    ) {
                                        Side {
                                            raw_label: Fact::Value(m.black_team_raw),
                                            points: score(m.black_pts),
                                            ..absent_side(m.status, Fact::NotApplicable)
                                        }
                                    } else {
                                        Side {
                                            raw_label: Fact::Value(m.black_team_raw),
                                            ..side(s, Fact::NotApplicable, score(m.black_pts))
                                        }
                                    },
                                    first_match_points: score(m.white_mp),
                                    second_match_points: score(m.black_mp),
                                    result: m.result.into(),
                                    status: m.status.into(),
                                    games: m
                                        .boards
                                        .into_iter()
                                        .map(|b| {
                                            let present = |name: &str| {
                                                b.white_name.as_deref() == Some(name)
                                                    || b.black_name.as_deref() == Some(name)
                                            };
                                            let absent = !present(&b.away_name);
                                            let first_absent = !present(&b.home_name);
                                            let mut f = participant(
                                                EventKind::Player,
                                                Fact::Value(b.home_name),
                                                Fact::Missing,
                                                scoped,
                                            );
                                            f.title = b.home_title.into();
                                            f.rating = b.home_rating.into();
                                            let mut s = participant(
                                                EventKind::Player,
                                                Fact::Value(b.away_name),
                                                Fact::Missing,
                                                scoped,
                                            );
                                            s.title = b.away_title.into();
                                            s.rating = b.away_rating.into();
                                            // Board score orientation is not established by the legacy DTO
                                            // for home/away vs white/black, so do not guess its outcome.
                                            Game {
                                                provider_id: Fact::Missing,
                                                board: owned_optional_text(b.board),
                                                first: if first_absent {
                                                    Side {
                                                        raw_label: f.name,
                                                        ..absent_side(b.status, Fact::NotApplicable)
                                                    }
                                                } else {
                                                    side(f, color(b.home_color), Fact::Missing)
                                                },
                                                second: if absent {
                                                    Side {
                                                        raw_label: s.name,
                                                        ..absent_side(b.status, Fact::NotApplicable)
                                                    }
                                                } else {
                                                    side(s, color(b.away_color), Fact::Missing)
                                                },
                                                status: b.status.into(),
                                                result: b.result.into(),
                                                outcome: if matches!(
                                                    b.status,
                                                    PairingStatus::Bye
                                                        | PairingStatus::Unpaired
                                                        | PairingStatus::Awarded
                                                        | PairingStatus::Forfeit
                                                ) {
                                                    Fact::NotApplicable
                                                } else if matches!(
                                                    b.status,
                                                    PairingStatus::Unplayed
                                                        | PairingStatus::Unknown
                                                ) {
                                                    Fact::Missing
                                                } else {
                                                    Fact::Unknown
                                                },
                                            }
                                        })
                                        .collect(),
                                    board_coverage: Coverage::Unknown,
                                }
                            })
                            .collect(),
                    })
                    .collect(),
            },
        ),
        ParsedSheet::IndividualPairings(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::Pairings {
                participant_kind: EventKind::Player,
                rounds: t
                    .rounds
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| RoundPairings {
                        round: owned_round(i, r.round, r.label, r.date, r.time),
                        matches: vec![],
                        games: r
                            .rows
                            .into_iter()
                            .map(|g| {
                                let absent = g.black_name.is_none();
                                let canonical_outcome =
                                    outcome(g.status, &g.result, Fact::Value(BoardColor::White));
                                let mut f = participant(
                                    EventKind::Player,
                                    Fact::Value(g.white_name),
                                    g.white_start_no.into(),
                                    scoped,
                                );
                                f.title = g.white_title.into();
                                f.rating = g.white_rating.into();
                                f.federation = g.white_federation.into();
                                let mut s = participant(
                                    EventKind::Player,
                                    g.black_name.into(),
                                    g.black_start_no.into(),
                                    scoped,
                                );
                                s.title = g.black_title.into();
                                s.rating = g.black_rating.into();
                                s.federation = g.black_federation.into();
                                Game {
                                    provider_id: Fact::Missing,
                                    board: owned_optional_text(g.board),
                                    first: side(
                                        f,
                                        if matches!(
                                            g.status,
                                            PairingStatus::Bye
                                                | PairingStatus::Unpaired
                                                | PairingStatus::Unknown
                                        ) {
                                            Fact::Unknown
                                        } else {
                                            Fact::Value(BoardColor::White)
                                        },
                                        score(g.white_pts),
                                    ),
                                    second: if absent {
                                        Side {
                                            raw_label: g.black_raw_label.into(),
                                            ..absent_side(
                                                g.status,
                                                if matches!(
                                                    g.status,
                                                    PairingStatus::Bye | PairingStatus::Unpaired
                                                ) {
                                                    Fact::NotApplicable
                                                } else {
                                                    Fact::Unknown
                                                },
                                            )
                                        }
                                    } else {
                                        side(s, Fact::Value(BoardColor::Black), score(g.black_pts))
                                    },
                                    status: g.status.into(),
                                    result: g.result.into(),
                                    outcome: canonical_outcome,
                                }
                            })
                            .collect(),
                    })
                    .collect(),
            },
        ),
        ParsedSheet::RoundSchedule(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::Schedule {
                rounds: t
                    .entries
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| owned_round(i, r.round, r.label, r.date, r.time))
                    .collect(),
            },
        ),
        ParsedSheet::PlayerHistory(t) => (
            t.title,
            t.metadata,
            t.warnings,
            TournamentView::PlayerHistory {
                subject: participant(
                    EventKind::Player,
                    fact(&t.player_name),
                    Fact::Missing,
                    scoped,
                ),
                entries: t
                    .rows
                    .into_iter()
                    .enumerate()
                    .map(|(i, h)| {
                        let absent = h.opponent_name.is_none();
                        let mut p = participant(
                            EventKind::Player,
                            h.opponent_name.into(),
                            h.opponent_start_no.into(),
                            scoped,
                        );
                        p.title = h.opponent_title.into();
                        p.rating = h.opponent_rating.into();
                        p.federation = h.opponent_federation.into();
                        let opponent_color = match h.color {
                            BoardColor::White => color(BoardColor::Black),
                            BoardColor::Black => color(BoardColor::White),
                            BoardColor::Unknown => Fact::Unknown,
                        };
                        HistoryEntry {
                            round: owned_round(i, Some(h.round), None, None, None),
                            game: Game {
                                provider_id: Fact::Missing,
                                board: h.board.into(),
                                first: side(
                                    participant(
                                        EventKind::Player,
                                        fact(&t.player_name),
                                        Fact::Missing,
                                        scoped,
                                    ),
                                    color(h.color),
                                    Fact::Missing,
                                ),
                                second: if absent {
                                    Side {
                                        raw_label: h.opponent_raw_label.into(),
                                        ..absent_side(
                                            h.status,
                                            if matches!(
                                                h.status,
                                                PairingStatus::Bye | PairingStatus::Unpaired
                                            ) {
                                                Fact::NotApplicable
                                            } else {
                                                opponent_color
                                            },
                                        )
                                    }
                                } else {
                                    side(p, opponent_color, score(h.opponent_pts))
                                },
                                status: h.status.into(),
                                result: h.result.into(),
                                // History result cells may be subject-perspective scalar or provider
                                // pair scores; retain them verbatim until orientation is proven.
                                outcome: if matches!(
                                    h.status,
                                    PairingStatus::Bye
                                        | PairingStatus::Unpaired
                                        | PairingStatus::Awarded
                                        | PairingStatus::Forfeit
                                ) {
                                    Fact::NotApplicable
                                } else if matches!(
                                    h.status,
                                    PairingStatus::Unplayed | PairingStatus::Unknown
                                ) {
                                    Fact::Missing
                                } else {
                                    Fact::Unknown
                                },
                            },
                        }
                    })
                    .collect(),
            },
        ),
    };
    Ok(TournamentSnapshot {
        omitted_provider_detail: !context.retain_provider_details,
        schema_version: TOURNAMENT_SCHEMA_VERSION,
        source: SourceEvidence {
            provider: TournamentProvider::ChessResults,
            chess_results_reference: context.reference.clone(),
            support: SupportLevel::OfficiallySupported,
            input_contract: ProviderInputContract::DocumentedProviderExport,
            event_id: context.reference.as_ref().map(|r| r.tnr.clone()).into(),
            section_id: Fact::Missing,
            revision: fact(&context.revision),
            observed_at: fact(&context.observed_at),
            published_update: fact(&metadata.last_update),
            authority: if scoped {
                Authority::OfficialPublished
            } else {
                Authority::SourceReported
            },
            coverage: Coverage::Unknown,
        },
        title: title.into(),
        time_control: normalize_time_control(
            metadata.time_control.as_deref(),
            TournamentProvider::ChessResults,
        ),
        metadata,
        view,
        warnings,
        provider_details,
    })
}

/// ForcePly parser admission tier, not a statement about provider endorsement,
/// acquisition authorization, every format, or a particular source fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportLevel {
    /// Qualified parser for a documented, provider-supplied export contract.
    #[serde(alias = "verified")]
    OfficiallySupported,
    /// Qualified parser within its declared scope, using an unofficial input contract.
    UnofficiallySupported,
    /// Limited or unqualified integration; check parser evidence for availability.
    #[serde(alias = "planned")]
    Experimental,
}

/// Form of input supported by the parser. Does not attest the acquisition path
/// or rights for any particular payload supplied by the host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderInputContract {
    /// Documented provider-supplied export format.
    DocumentedProviderExport,
    /// Unofficial/ad-hoc provider envelope supplied by the caller.
    UnofficialProviderEnvelope,
    /// No admitted input contract, or older serialized metadata omitted it.
    #[default]
    Unspecified,
}

/// Independent parser evidence/availability, distinct from the provider input contract.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderParserEvidence {
    /// Representative inputs independently qualified within the stated scope.
    QualifiedWithinScope,
    /// An implemented parser has limited or incomplete qualification.
    Limited,
    /// No parser is shipped; a provider namespace or roadmap item alone is not support.
    NotImplemented,
    /// Older serialized metadata did not report this evidence explicitly.
    #[default]
    Unknown,
}

/// Static capabilities and evidence level. No provider endorsement is implied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSupport {
    /// Provider namespace.
    pub provider: TournamentProvider,
    /// Admission level for this release.
    pub level: SupportLevel,
    /// Form of input admitted by the parser, independent of fact authority.
    #[serde(default)]
    pub input_contract: ProviderInputContract,
    /// Parser availability and breadth of qualification, independent of transport.
    #[serde(default)]
    pub parser_evidence: ProviderParserEvidence,
    /// Human-readable exact scope.
    pub scope: String,
    /// True only if this library implements provider transport (none do).
    pub fetch_supported: bool,
}

/// Query the admission matrix without performing network or parsing work.
pub fn provider_support() -> Vec<ProviderSupport> {
    use ProviderInputContract::*;
    use ProviderParserEvidence::*;
    use SupportLevel::*;
    use TournamentProvider::*;
    [
        (ChessResults, OfficiallySupported, DocumentedProviderExport, QualifiedWithinScope,
            "Provider-supplied XLSX export tables; real reference and synthetic qualification"),
        (ChessCom, UnofficiallySupported, UnofficialProviderEnvelope, QualifiedWithinScope,
            "Caller-supplied bounded Events room JSON; qualified observed facts only within declared capabilities, provisional rankings and no live transport"),
        (Lichess, Experimental, Unspecified, NotImplemented,
            "Documented broadcast snapshots; parser not implemented"),
        (FideTrf, Experimental, Unspecified, NotImplemented,
            "Local tournament report files; parser not implemented"),
        (SwissManager, Experimental, Unspecified, NotImplemented,
            "Lawful local tournament files; parser not implemented"),
    ].into_iter().map(|(provider,level,input_contract,parser_evidence,scope)| ProviderSupport{
        provider,level,input_contract,parser_evidence,scope:scope.to_owned(),fetch_supported:false
    }).collect()
}

/// Competition families for scoped Chess.com room-parser evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomCapabilityFormat {
    /// Supported standard individual Swiss format.
    IndividualSwiss,
    /// Individual round-robin variants.
    IndividualRoundRobin,
    /// Individual match/knockout observations, without official placement.
    IndividualMatchKnockout,
    /// Team match envelope with source-observed boards.
    TeamMatch,
    /// Other known team Swiss or round-robin formats.
    TeamSwissRoundRobin,
    /// Any room format, including unknown or conflicting format.
    Any,
}
/// Independent capabilities, not a blanket provider endorsement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomCapabilityKind {
    /// Stable roster, pairings and schedule facts from caller-supplied data.
    ObservedTables,
    /// Observed standard game or board points.
    ObservedPoints,
    /// Provisional ordering, not official rank.
    ProvisionalRanking,
    /// Derived match points, only when caller attests complete scored boards.
    AttestedMatchPoints,
    /// Official published rank/placement.
    OfficialRanking,
    /// Fetch/auth/cache/live provider integration.
    LiveTransport,
}
/// Evidence boundary for a narrowly specified room capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomCapabilityEvidence {
    /// Actual caller-supplied observations independently checked.
    Verified,
    /// Synthetic/adversarial fixtures only or incomplete external oracle.
    Experimental,
    /// Not provided by this library.
    Unsupported,
}
/// Scoped caller-supplied room support; does not change source authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomCapability {
    /// Admitted competition format.
    pub format: RoomCapabilityFormat,
    /// Specific operation.
    pub capability: RoomCapabilityKind,
    /// Evidence level, not source authority or transport certification.
    pub evidence: RoomCapabilityEvidence,
    /// Precise limitation of the verified/experimental contract.
    pub scope: String,
}
/// Query scoped Chess.com room capabilities without accessing any provider.
pub fn chesscom_room_capabilities() -> Vec<RoomCapability> {
    use RoomCapabilityEvidence::*;
    use RoomCapabilityFormat::*;
    use RoomCapabilityKind::*;
    [
        (IndividualSwiss, ObservedTables, Verified, "Caller-supplied standard Swiss identities, roster, pairings, schedule; six actual rooms, no coverage guarantee"),
        (IndividualSwiss, ObservedPoints, Verified, "Standard game points including explicit byes; independent actual outcome sums"),
        (IndividualSwiss, ProvisionalRanking, Experimental, "Derived SB/wins or validated provider override; official overlap is partial, not an official placement guarantee"),
        (IndividualRoundRobin, ObservedTables, Experimental, "Synthetic/adversarial evidence only"),
        (IndividualRoundRobin, ObservedPoints, Experimental, "Standard scoring only"),
        (IndividualRoundRobin, ProvisionalRanking, Experimental, "Provisional only"),
        (IndividualMatchKnockout, ObservedTables, Verified, "Caller-supplied observations; placements withheld"),
        (IndividualMatchKnockout, ObservedPoints, Verified, "Observed score totals only, not knockout placements"),
        (TeamMatch, ObservedTables, Verified, "Actual global-board team groups and identities; not evidence of match completion"),
        (TeamMatch, ObservedPoints, Verified, "Observed board-point sums on two actual Olympiad inputs"),
        (TeamMatch, AttestedMatchPoints, Verified, "Independent match-point sums on two actual inputs ONLY with separately attested board count and standard match rules"),
        (TeamMatch, ProvisionalRanking, Experimental, "Only completed match-point observations; generic ordering differs from official tiebreak placement"),
        (TeamSwissRoundRobin, ObservedTables, Experimental, "Synthetic/adversarial evidence only"),
        (TeamSwissRoundRobin, ObservedPoints, Experimental, "Standard game scoring only"),
        (TeamSwissRoundRobin, AttestedMatchPoints, Experimental, "Requires verified completion; synthetic evidence"),
        (Any, OfficialRanking, Unsupported, "Use an explicitly linked verified official source; room observations are not official standings"),
        (Any, LiveTransport, Unsupported, "Fetching, credentials, cache and provider availability belong to the host"),
    ].into_iter().map(|(format,capability,evidence,scope)|RoomCapability{format,capability,evidence,scope:scope.to_owned()}).collect()
}

/// Request only the room views an application actually needs. Stable output order
/// is standings, starting list, pairings, schedule, regardless of request order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomViewKind {
    /// Provisional standings.
    Standings,
    /// Derived roster.
    StartingList,
    /// Pairings and team board details.
    Pairings,
    /// Derived round schedule.
    Schedule,
}
/// Explicit experimental room context. No provider event ID is inferred from name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExperimentalRoomContext {
    /// Optional view subset, none requests all four. Empty requests observations only.
    pub requested_views: Option<Vec<RoomViewKind>>,
    /// Include separate source-observed typed IDs/games/rounds; default false avoids
    /// duplicating observed and derived pairing materialization.
    pub include_observations: bool,
    /// Opt into full original room plus legacy derived table DTOs; default false.
    pub retain_provider_details: bool,
    /// Caller-known identifier of the supplied room/event, if available.
    pub event_id: Option<String>,
    /// Caller-known section identifier.
    pub section_id: Option<String>,
    /// Immutable revision token, when available.
    pub revision: Option<String>,
    /// Caller observation timestamp, as supplied.
    pub observed_at: Option<String>,
}

/// Provider-reported game occurrence with its raw round linkage and table number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservedGame {
    /// Provider round identifier, when supplied.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub round_id: Fact<String>,
    /// Alternative source round slug, not silently reinterpreted.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub round_slug: Fact<String>,
    /// Team match table number, separate from board number.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub table: Fact<String>,
    /// First team's source label.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub first_team: Fact<String>,
    /// Second team's source label.
    #[serde(default, skip_serializing_if = "Fact::is_missing")]
    pub second_team: Fact<String>,
    /// Same canonical game type as other tournament views.
    pub game: Game,
}

fn observed_player(p: &crate::room::ChessComPlayer) -> Participant {
    let (pid, ns) = if !p.username.trim().is_empty() {
        (
            optional_text(&p.username),
            Fact::Value(IdentityNamespace::ChessComUsername),
        )
    } else if let Some(id) = p.id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        (
            Fact::Value(id.to_owned()),
            Fact::Value(IdentityNamespace::ChessComPlayerId),
        )
    } else {
        (Fact::Missing, Fact::Missing)
    };
    let mut r = participant(EventKind::Player, fact(&p.name), pid, false);
    r.id_namespace = ns;
    r.title = p
        .title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .into();
    r.fide_id = fact(&p.fide_id);
    r.federation = p.federation.clone().or_else(|| p.fed.clone()).into();
    r.rating = crate::room::rating(p).into();
    r.team_name = fact(&p.team);
    r
}
/// Experimental multi-view snapshot. No ranking is official and no live feed verified.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentalRoomSnapshot {
    /// Observed games with source-scoped IDs, original board/table distinction and
    /// colors. Separate from provisional game projections inside derived table views.
    pub observed_games: Option<Vec<ObservedGame>>,
    /// Derived table views sharing the same source observation.
    pub views: Vec<TournamentSnapshot>,
    /// Original bounded caller-supplied minimal room projection; includes identity
    /// claims, round IDs, games, timestamps and provider-specific evidence.
    pub observed: Option<crate::room::ChessComRoom>,
    /// Ranking/scoring assumptions and timestamp interpretation from existing core.
    pub derivation: crate::room::RoomDerivationInfo,
    /// Provider roster occurrences, never joined to derived rows by display name.
    pub observed_participants: Option<Vec<Participant>>,
    /// Provider round identity and ordering claims, independent of derived round labels.
    pub observed_rounds: Option<Vec<Round>>,
    /// Shared derivation diagnostics.
    pub warnings: Vec<ParseWarning>,
}

/// Experimentally derive canonical views from the typed, bounded room observation.
/// Deliberately opt-in; no verified live provider ingestion, no HTTP access.
pub fn project_experimental_chesscom_room(
    room: crate::room::ChessComRoom,
    context: &ExperimentalRoomContext,
    limits: &crate::room::RoomLimits,
) -> Result<ExperimentalRoomSnapshot, PlyResultsError> {
    for v in [
        &context.event_id,
        &context.section_id,
        &context.revision,
        &context.observed_at,
    ] {
        if v.as_ref().is_some_and(|s| s.len() > limits.max_field_bytes) {
            return Err(PlyResultsError::resource_limit(
                "experimental context exceeds text budget",
                "snapshot_context_limit",
            ));
        }
    }
    crate::room::validate_js_numeric(&room)?;
    use RoomViewKind::{Pairings, Schedule, Standings, StartingList};
    let default = [Standings, StartingList, Pairings, Schedule];
    let requested = context.requested_views.as_deref().unwrap_or(&default);
    if requested.len() > 4
        || requested
            .iter()
            .enumerate()
            .any(|(i, v)| requested[..i].contains(v))
    {
        return Err(PlyResultsError::invalid_input(
            "duplicate or excessive room view selection",
            "snapshot_view_selection",
        ));
    }
    let want = |kind| requested.contains(&kind);
    let (derived, supplementary, id_map) = crate::room::derive_parts_with_identities(
        &room,
        limits,
        want(StartingList) || want(Schedule),
        want(Pairings),
    )?;
    let mut sheets = Vec::with_capacity(requested.len());
    if want(Standings) && id_map.standings_supported {
        sheets.push(ParsedSheet::Standings(derived.standings));
    }
    let (starting, schedule) = supplementary.map_or((None, None), |(a, b)| (Some(a), Some(b)));
    if want(StartingList)
        && let Some(t) = starting
    {
        sheets.push(ParsedSheet::StartingList(t));
    }
    if want(Pairings) {
        sheets.push(match derived.pairings {
            crate::room::RoomPairings::Individual(t) => ParsedSheet::IndividualPairings(t),
            crate::room::RoomPairings::Team(t) => ParsedSheet::TeamPairings(t),
        });
    }
    if want(Schedule)
        && let Some(t) = schedule
    {
        sheets.push(ParsedSheet::RoundSchedule(t));
    }
    let coverage = match room.complete {
        Some(true) => Coverage::Complete,
        Some(false) => Coverage::Partial,
        None => Coverage::Unknown,
    };
    let primary_time = room
        .time_control
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let alternate_time = room
        .time_controls
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let room_time_control = match (primary_time, alternate_time) {
        (Some(a), Some(b)) if a != b => Fact::Unknown,
        (a, b) => normalize_time_control(a.or(b), TournamentProvider::ChessCom),
    };
    let mut views = Vec::with_capacity(sheets.len());
    let projection_context = ChessResultsContext {
        retain_provider_details: context.retain_provider_details,
        ..Default::default()
    };
    let apply_player_identity = |p: &mut Participant, player_ix: Option<usize>| {
        let Some(ix) = player_ix else {
            return;
        };
        let Some(src) = id_map.players.get(ix) else {
            return;
        };
        let obs = observed_player(src);
        p.name = obs.name;
        p.provider_id = obs.provider_id;
        p.id_namespace = obs.id_namespace;
        p.fide_id = obs.fide_id;
        p.title = obs.title;
        p.rating = obs.rating;
        p.federation = obs.federation;
        p.team_name = obs.team_name;
    };
    let apply_game_ref = |game: &mut Game, info: &crate::room::GameSideRef| {
        if let Some(id) = &info.game_id {
            game.provider_id = Fact::Value(id.clone());
        }
        if let Some(st) = info.game_status {
            game.status = st;
            game.outcome = if info
                .result
                .as_deref()
                .is_some_and(|r| !r.is_empty() && r != "*")
            {
                Fact::Unknown
            } else {
                Fact::Missing
            };
        }
        if info.first_bye {
            game.first = absent_side(PairingStatus::Bye, Fact::NotApplicable);
        } else if let Fact::Value(ref mut p) = game.first.participant {
            let had_fallback_name = p.name.clone();
            apply_player_identity(p, info.first_player);
            if matches!(p.name, Fact::Missing) && matches!(had_fallback_name, Fact::Value(_)) {
                game.first.raw_label = had_fallback_name;
            }
        }
        if info.second_bye {
            game.second = absent_side(PairingStatus::Bye, Fact::NotApplicable);
        } else if let Fact::Value(ref mut p) = game.second.participant {
            let had_fallback_name = p.name.clone();
            apply_player_identity(p, info.second_player);
            if matches!(p.name, Fact::Missing) && matches!(had_fallback_name, Fact::Value(_)) {
                game.second.raw_label = had_fallback_name;
            }
        }
        if game.status == GameStatus::Played && matches!(game.outcome, Fact::Unknown) {
            // Preserve exact chess outcome on team board games where home/away color is known.
            game.outcome = outcome(
                PairingStatus::Played,
                &info.result,
                Fact::Value(BoardColor::White),
            );
        }
    };
    for sheet in sheets {
        let mut v = project_sheet(sheet, &projection_context)?;
        match &mut v.view {
            TournamentView::Standings {
                participant_kind: EventKind::Player,
                rows,
                ..
            } => {
                for (row, &pid) in rows.iter_mut().zip(&id_map.standings_players) {
                    apply_player_identity(&mut row.participant, pid);
                }
            }
            TournamentView::StartingList {
                participant_kind: EventKind::Player,
                rows,
                ..
            } => {
                for (row, &pid) in rows.iter_mut().zip(&id_map.starting_list_players) {
                    apply_player_identity(&mut row.participant, pid);
                }
            }
            TournamentView::Pairings {
                participant_kind: EventKind::Player,
                rounds,
            } => {
                for (round_view, round_ids) in rounds.iter_mut().zip(&id_map.individual_games) {
                    for (game, info) in round_view.games.iter_mut().zip(round_ids) {
                        apply_game_ref(game, info);
                    }
                }
            }
            TournamentView::Pairings {
                participant_kind: EventKind::Team,
                rounds,
            } => {
                for (round_view, match_ids) in rounds.iter_mut().zip(&id_map.team_board_games) {
                    for (m, board_ids) in round_view.matches.iter_mut().zip(match_ids) {
                        for (game, info) in m.games.iter_mut().zip(board_ids) {
                            apply_game_ref(game, info);
                        }
                    }
                }
            }
            _ => {}
        }
        v.provider_details = match v.provider_details {
            Some(ProviderDetails::ChessResults { sheet, .. }) => {
                Some(ProviderDetails::ChessComDerived { sheet })
            }
            _ => None,
        };
        v.source = SourceEvidence {
            provider: TournamentProvider::ChessCom,
            chess_results_reference: None,
            support: SupportLevel::UnofficiallySupported,
            input_contract: ProviderInputContract::UnofficialProviderEnvelope,
            event_id: fact(&context.event_id),
            section_id: fact(&context.section_id),
            revision: fact(&context.revision),
            observed_at: fact(&context.observed_at),
            published_update: Fact::Missing,
            authority: Authority::DerivedProvisional,
            coverage,
        };
        v.time_control = room_time_control.clone();
        v.omitted_provider_detail = !context.retain_provider_details;
        views.push(v);
    }
    let observed_participants = context
        .include_observations
        .then(|| room.players.iter().map(observed_player).collect());
    let mut observation_warnings = vec![];
    let observed_games = context.include_observations.then(|| {
        room.games
            .iter()
            .map(|g| {
                let (status, points) = crate::room::result_status(g, &mut observation_warnings);
                let score = match (status, points) {
                    (PairingStatus::Played, Some((4, 0))) => Fact::Value(GameOutcome::WhiteWin),
                    (PairingStatus::Played, Some((0, 4))) => Fact::Value(GameOutcome::BlackWin),
                    (PairingStatus::Played, Some((2, 2))) => Fact::Value(GameOutcome::Draw),
                    (
                        PairingStatus::Bye
                        | PairingStatus::Unpaired
                        | PairingStatus::Awarded
                        | PairingStatus::Forfeit,
                        _,
                    ) => Fact::NotApplicable,
                    (PairingStatus::Unplayed, _) => {
                        if g.result.as_ref().is_some_and(|r| !r.is_empty() && r != "*") {
                            Fact::Unknown
                        } else {
                            Fact::Missing
                        }
                    }
                    _ => Fact::Unknown,
                };
                let mut white = observed_player(&g.white);
                let mut black = observed_player(&g.black);
                if matches!(white.title, Fact::Missing) {
                    white.title = g
                        .white_title
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .into();
                }
                if matches!(black.title, Fact::Missing) {
                    black.title = g
                        .black_title
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .into();
                }
                if matches!(white.provider_id, Fact::Missing)
                    && let Some(id) = g
                        .white_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                {
                    white.provider_id = Fact::Value(id.to_owned());
                    white.id_namespace = Fact::Value(IdentityNamespace::ChessComPlayerId);
                }
                if matches!(black.provider_id, Fact::Missing)
                    && let Some(id) = g
                        .black_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                {
                    black.provider_id = Fact::Value(id.to_owned());
                    black.id_namespace = Fact::Value(IdentityNamespace::ChessComPlayerId);
                }

                if matches!(white.rating, Fact::Missing) {
                    white.rating = g
                        .white_elo
                        .filter(|n| *n >= 0)
                        .map(|n| n.to_string())
                        .into();
                }
                if matches!(black.rating, Fact::Missing) {
                    black.rating = g
                        .black_elo
                        .filter(|n| *n >= 0)
                        .map(|n| n.to_string())
                        .into();
                }
                let white_bye = crate::room::is_explicit_bye_player(
                    &g.white,
                    g.metadata
                        .as_ref()
                        .and_then(|m| m.source_white_name.as_deref()),
                );
                let black_bye = crate::room::is_explicit_bye_player(
                    &g.black,
                    g.metadata
                        .as_ref()
                        .and_then(|m| m.source_black_name.as_deref()),
                );
                ObservedGame {
                    round_id: fact(&g.round_id),
                    round_slug: fact(&g.round_slug),
                    table: g.table.map(|n| n.to_string()).into(),
                    first_team: fact(&g.white_team),
                    second_team: fact(&g.black_team),
                    game: Game {
                        provider_id: fact(&g.id),
                        board: g.board.map(|n| n.to_string()).into(),
                        first: if status == PairingStatus::Bye
                            && crate::room::absent_bye_side(
                                &g.white,
                                g.white_id.as_deref(),
                                white_bye,
                            ) {
                            absent_side(status, Fact::NotApplicable)
                        } else {
                            side(
                                white,
                                if status == PairingStatus::Bye {
                                    Fact::Unknown
                                } else {
                                    Fact::Value(BoardColor::White)
                                },
                                Fact::Missing,
                            )
                        },
                        second: if status == PairingStatus::Bye
                            && crate::room::absent_bye_side(
                                &g.black,
                                g.black_id.as_deref(),
                                black_bye,
                            ) {
                            absent_side(status, Fact::NotApplicable)
                        } else {
                            side(black, Fact::Value(BoardColor::Black), Fact::Missing)
                        },
                        status: if status == PairingStatus::Unplayed {
                            crate::room::canonical_unplayed_status(g)
                                .unwrap_or(GameStatus::Unplayed)
                        } else {
                            status.into()
                        },
                        result: fact(&g.result),
                        outcome: score,
                    },
                }
            })
            .collect()
    });
    let observed_rounds = context.include_observations.then(|| {
        room.rounds
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let identifier = r.round_number.map(|n| n.to_string());
                let mut r1 = round(i, &identifier, &r.name, &None, &None);
                r1.provider_id = fact(&r.id);
                r1.alternate_id = fact(&r.slug);
                r1.scheduled.timestamp = fact(&r.start_at);
                r1.scheduled.end_timestamp = fact(&r.end_at);
                r1.status = r
                    .finished
                    .map(|f| {
                        if f {
                            RoundStatus::Finished
                        } else {
                            RoundStatus::NotFinished
                        }
                    })
                    .into();
                r1
            })
            .collect()
    });
    Ok(ExperimentalRoomSnapshot {
        views,
        observed_games,
        observed: context.retain_provider_details.then_some(room),
        derivation: derived.derivation,
        observed_participants,
        observed_rounds,
        warnings: derived.warnings,
    })
}

/// Experimentally parse bounded caller-supplied room JSON and derive canonical views.
#[cfg(feature = "room-json")]
pub fn parse_experimental_chesscom_room(
    bytes: &[u8],
    context: &ExperimentalRoomContext,
    limits: &crate::room::RoomLimits,
) -> Result<ExperimentalRoomSnapshot, PlyResultsError> {
    project_experimental_chesscom_room(
        crate::room::decode_room_json(bytes, limits)?,
        context,
        limits,
    )
}
