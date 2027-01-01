//! Bounded structural observations of caller-supplied Chess.com Events catalogue envelopes.
//! No transport, playable-round construction, or completeness inference.
use crate::PlyResultsError;
use serde::{Deserialize, Serialize, de};
use std::collections::BTreeSet;

const HARD_MAX_CHILDREN: usize = 1024;
const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// Independent limits for the catalogue metadata projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CatalogueLimits {
    /// Maximum bytes in the supplied JSON envelope.
    pub max_json_bytes: usize,
    /// Maximum explicitly supplied child rooms and advertised room IDs.
    pub max_children: usize,
    /// Maximum bytes per projected text field.
    pub max_field_bytes: usize,
}
impl Default for CatalogueLimits {
    fn default() -> Self {
        Self {
            max_json_bytes: 8 * 1024 * 1024,
            max_children: 256,
            max_field_bytes: 4096,
        }
    }
}

/// Structural kind, not a statement that a tournament is playable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogueKind {
    /// A collection of tournament room references.
    Index,
    /// A tournament room or room reference.
    Room,
    /// Insufficient explicit structural evidence.
    Unknown,
}

/// Which wrapper provided the metadata; not a coverage certificate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogueScope {
    /// Explicit index or room detail wrapper.
    Detail,
    /// Explicit event search summary wrapper.
    Summary,
    /// Unwrapped envelope, scope not established.
    Unspecified,
}

/// Explicit competition structure, independent of supported ranking rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompetitionKind {
    /// Consistent explicit team evidence.
    Team,
    /// Consistent explicit individual evidence.
    Individual,
    /// No positive evidence.
    Unknown,
    /// Explicit format evidence disagrees.
    Conflicting,
}

/// Raw provider identity and date fields, without timestamp inference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogueIdentity {
    /// Provider ID, preserved as text, including numeric IDs without JS precision loss.
    pub id: Option<String>,
    /// Exact source slug, not a generated URL.
    pub slug: String,
    /// Exact display name.
    pub name: String,
    /// Raw published startDate, if present.
    pub start_date: Option<i64>,
    /// Raw published startTime, if present.
    pub start_time: Option<i64>,
    /// Raw published startAt, if present.
    pub start_at: Option<String>,
    /// Raw published endDate, if present.
    pub end_date: Option<i64>,
    /// Raw published endTime, if present.
    pub end_time: Option<i64>,
    /// Raw published endAt, if present.
    pub end_at: Option<String>,
    /// Raw published status, not normalized to a live/finished claim.
    pub status: Option<String>,
    /// Raw published type discriminator, if supplied.
    pub source_type: Option<String>,
    /// Raw published eventType (not a ranking certificate).
    pub event_type: Option<String>,
    /// Raw published format label.
    pub format: Option<String>,
    /// Raw expected board count if explicitly supplied; not evidence of team structure alone.
    pub expected_boards: Option<u32>,
    /// Explicit competition structure for a room reference.
    pub competition: CompetitionKind,
}

/// A structural observation; advertised IDs do not prove complete membership.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogueObservation {
    /// Source-specific parser namespace; never inferred from the payload.
    pub provider: crate::tournament::TournamentProvider,
    /// Classified shape.
    pub kind: CatalogueKind,
    /// Source wrapper scope.
    pub scope: CatalogueScope,
    /// Metadata when admitted. Unknown shapes may have none.
    pub identity: Option<CatalogueIdentity>,
    /// Explicitly observed child room references in provider order. None means absent.
    pub children: Option<Vec<CatalogueIdentity>>,
    /// Explicit numeric advertised room IDs, independent of supplied detail rows.
    pub advertised_room_ids: Option<Vec<String>>,
}

fn invalid(detail: &'static str) -> PlyResultsError {
    PlyResultsError::invalid_input("invalid catalogue envelope", detail)
}
fn conflict(detail: &'static str) -> PlyResultsError {
    PlyResultsError::shape_changed("conflicting catalogue evidence", detail)
}
fn exceeded() -> PlyResultsError {
    PlyResultsError::with_detail(
        crate::ErrorCode::ResourceLimit,
        "catalogue projection exceeds resource limits",
        "catalogue_limit",
    )
}

#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawIdentity {
    #[serde(deserialize_with = "source_id")]
    id: Option<String>,
    slug: Option<String>,
    name: Option<String>,
    start_date: Option<i64>,
    start_time: Option<i64>,
    start_at: Option<String>,
    end_date: Option<i64>,
    end_time: Option<i64>,
    end_at: Option<String>,
    status: Option<String>,
    #[serde(rename = "type")]
    kind_token: Option<String>,
    event_type: Option<String>,
    format: Option<String>,
    expected_boards: Option<u32>,
}
fn source_id<'de, D: de::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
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

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawNode {
    #[serde(deserialize_with = "source_id")]
    id: Option<String>,
    slug: Option<String>,
    name: Option<String>,
    start_date: Option<i64>,
    start_time: Option<i64>,
    start_at: Option<String>,
    end_date: Option<i64>,
    end_time: Option<i64>,
    end_at: Option<String>,
    status: Option<String>,
    #[serde(rename = "type")]
    kind_token: Option<String>,
    event_type: Option<String>,
    format: Option<String>,
    expected_boards: Option<u32>,
    #[serde(deserialize_with = "source_id")]
    room_ids: Option<String>,
    #[serde(deserialize_with = "child_rows")]
    rooms: Option<Vec<RawIdentity>>,
    #[serde(deserialize_with = "object_opt")]
    index: Option<Box<RawNode>>,
    #[serde(deserialize_with = "object_opt")]
    room: Option<Box<RawNode>>,
    #[serde(deserialize_with = "object_opt")]
    event: Option<Box<RawNode>>,
}
// Outer response status/name/date may not describe the enclosed entity.
// Borrow these JSON values. Decode only flat authoritative metadata, never
// rescan the whole games/players payload or allocate ignored transport fields.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RawEnvelope<'a> {
    #[serde(deserialize_with = "source_id")]
    id: Option<String>,
    slug: Option<String>,
    #[serde(borrow)]
    name: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    start_date: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    start_time: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    start_at: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    end_date: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    end_time: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    end_at: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    status: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    format: Option<&'a serde_json::value::RawValue>,
    #[serde(borrow)]
    expected_boards: Option<&'a serde_json::value::RawValue>,
    #[serde(rename = "type")]
    kind_token: Option<String>,
    event_type: Option<String>,
    #[serde(deserialize_with = "source_id")]
    room_ids: Option<String>,
    #[serde(deserialize_with = "child_rows")]
    rooms: Option<Vec<RawIdentity>>,
    #[serde(deserialize_with = "object_opt")]
    index: Option<Box<RawNode>>,
    #[serde(deserialize_with = "object_opt")]
    room: Option<Box<RawNode>>,
    #[serde(deserialize_with = "object_opt")]
    event: Option<Box<RawNode>>,
}
impl RawEnvelope<'_> {
    fn into_flat(self) -> Result<RawNode, PlyResultsError> {
        fn field<T: de::DeserializeOwned>(
            raw: Option<&serde_json::value::RawValue>,
        ) -> Result<Option<T>, PlyResultsError> {
            raw.map(|v| {
                serde_json::from_str(v.get()).map_err(|_| invalid("invalid_catalogue_metadata"))
            })
            .transpose()
        }
        Ok(RawNode {
            id: self.id,
            slug: self.slug,
            name: field(self.name)?,
            start_date: field(self.start_date)?,
            start_time: field(self.start_time)?,
            start_at: field(self.start_at)?,
            end_date: field(self.end_date)?,
            end_time: field(self.end_time)?,
            end_at: field(self.end_at)?,
            status: field(self.status)?,
            format: field(self.format)?,
            expected_boards: field(self.expected_boards)?,
            kind_token: self.kind_token,
            event_type: self.event_type,
            room_ids: self.room_ids,
            rooms: self.rooms,
            index: self.index,
            room: self.room,
            event: self.event,
        })
    }
}

impl RawNode {
    fn identity(
        self,
        limits: &CatalogueLimits,
        required: bool,
        classify_competition: bool,
    ) -> Result<Option<CatalogueIdentity>, PlyResultsError> {
        project_identity(
            RawIdentity {
                id: self.id,
                slug: self.slug,
                name: self.name,
                start_date: self.start_date,
                start_time: self.start_time,
                start_at: self.start_at,
                end_date: self.end_date,
                end_time: self.end_time,
                end_at: self.end_at,
                status: self.status,
                kind_token: self.kind_token,
                event_type: self.event_type,
                format: self.format,
                expected_boards: self.expected_boards,
            },
            limits,
            required,
            classify_competition,
        )
    }
    fn has_wrapper(&self) -> bool {
        self.index.is_some() || self.room.is_some() || self.event.is_some()
    }
}

// Reject positional arrays at every object boundary.
struct Object<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> de::Visitor<'de> for Visitor<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a catalogue object")
            }
            fn visit_map<M: de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map)).map(Object)
            }
        }
        d.deserialize_map(Visitor(std::marker::PhantomData))
    }
}
fn object_opt<'de, D: de::Deserializer<'de>>(d: D) -> Result<Option<Box<RawNode>>, D::Error> {
    Ok(Option::<Object<RawNode>>::deserialize(d)?.map(|v| Box::new(v.0)))
}

// Bounded streaming sequence visitor. Ignored non-catalogue fields never become
// JSON values or allocated game/player arrays.
fn child_rows<'de, D: de::Deserializer<'de>>(d: D) -> Result<Option<Vec<RawIdentity>>, D::Error> {
    struct Rows(Vec<RawIdentity>);
    impl<'de> Deserialize<'de> for Rows {
        fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = Rows;
                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("a bounded child-room array")
                }
                fn visit_seq<S: de::SeqAccess<'de>>(self, mut seq: S) -> Result<Rows, S::Error> {
                    let mut rows = Vec::new();
                    while rows.len() < HARD_MAX_CHILDREN {
                        match seq.next_element::<Object<RawIdentity>>()? {
                            Some(row) => rows.push(row.0),
                            None => return Ok(Rows(rows)),
                        }
                    }
                    if seq.next_element::<de::IgnoredAny>()?.is_some() {
                        return Err(de::Error::custom("catalogue_child_limit"));
                    }
                    Ok(Rows(rows))
                }
            }
            d.deserialize_seq(Visitor)
        }
    }
    Ok(Option::<Rows>::deserialize(d)?.map(|rows| rows.0))
}

fn project_identity(
    raw: RawIdentity,
    limits: &CatalogueLimits,
    required: bool,
    classify_competition: bool,
) -> Result<Option<CatalogueIdentity>, PlyResultsError> {
    for text in [
        raw.id.as_deref(),
        raw.slug.as_deref(),
        raw.name.as_deref(),
        raw.start_at.as_deref(),
        raw.end_at.as_deref(),
        raw.status.as_deref(),
        raw.kind_token.as_deref(),
        raw.event_type.as_deref(),
        raw.format.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if text.len() > limits.max_field_bytes {
            return Err(exceeded());
        }
    }
    if [raw.start_date, raw.start_time, raw.end_date, raw.end_time]
        .into_iter()
        .flatten()
        .any(|n| !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&n))
    {
        return Err(invalid("catalogue_date_precision"));
    }
    if raw.id.as_deref().is_some_and(|s| {
        s.trim().is_empty()
            || s.chars().any(char::is_control)
            || (s.bytes().all(|b| b.is_ascii_digit()) && positive_id(s).is_none())
    }) {
        return Err(invalid("catalogue_identity"));
    }
    let (Some(slug), Some(name)) = (raw.slug, raw.name) else {
        return if required {
            Err(invalid("catalogue_identity"))
        } else {
            Ok(None)
        };
    };
    if slug.trim().is_empty()
        || slug.trim() != slug
        || !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        || matches!(slug.as_str(), "." | "..")
        || name.trim().is_empty()
        || name.chars().any(char::is_control)
    {
        return Err(invalid("catalogue_identity"));
    }
    if classify_competition
        && [raw.kind_token.as_deref(), raw.event_type.as_deref()]
            .into_iter()
            .flatten()
            .any(|v| kind_token(v) == Some(CatalogueKind::Index))
    {
        return Err(conflict("index_claims_room_identity"));
    }
    let competition = if classify_competition {
        competition_kind(raw.event_type.as_deref(), raw.format.as_deref())
    } else {
        CompetitionKind::Unknown
    };
    Ok(Some(CatalogueIdentity {
        id: raw.id,
        slug,
        name,
        start_date: raw.start_date,
        start_time: raw.start_time,
        start_at: raw.start_at,
        end_date: raw.end_date,
        end_time: raw.end_time,
        end_at: raw.end_at,
        status: raw.status,
        source_type: raw.kind_token,
        event_type: raw.event_type,
        format: raw.format,
        expected_boards: raw.expected_boards,
        competition,
    }))
}
// Reuse the room parser's known-token vocabulary, but not EventKind's
// unsupported→Player fallback or the substring "team" guess.
fn competition_kind(event_type: Option<&str>, format: Option<&str>) -> CompetitionKind {
    fn token(s: Option<&str>) -> Option<&'static str> {
        let (label, _) = crate::room::classify_format_token(s?);
        match label {
            "ind_rank" | "ind_norank" | "ind_generic" | "team_rank" | "team_norank"
            | "team_generic" => Some(label),
            _ => None,
        }
    }
    let a = token(event_type);
    let b = token(format);
    // An unrecognized nonempty qualifier can change a generic Swiss/match
    // format's structural meaning. Do not default to individual in that case.
    // "room"/"index" are structural tokens, not competition-format qualifiers.
    let unknown_qualifier = [event_type, format]
        .into_iter()
        .flatten()
        .any(|s| !s.trim().is_empty() && kind_token(s).is_none() && token(Some(s)).is_none());
    match (a, b) {
        (None, None) => CompetitionKind::Unknown,
        (Some("ind_generic"), Some(t)) | (Some(t), Some("ind_generic"))
            if t.starts_with("team_") =>
        {
            CompetitionKind::Conflicting
        }
        (Some("team_rank"), Some("ind_norank" | "team_norank"))
        | (Some("ind_norank" | "team_norank"), Some("team_rank"))
        | (Some("team_norank"), Some("ind_rank"))
        | (Some("ind_rank"), Some("team_norank"))
        | (Some("ind_rank"), Some("ind_norank"))
        | (Some("ind_norank"), Some("ind_rank")) => CompetitionKind::Conflicting,
        _ if a.is_some_and(|t| t.starts_with("team_"))
            || b.is_some_and(|t| t.starts_with("team_")) =>
        {
            CompetitionKind::Team
        }
        _ if unknown_qualifier && a != Some("ind_generic") && b != Some("ind_generic") => {
            CompetitionKind::Unknown
        }
        _ => CompetitionKind::Individual,
    }
}

fn kind_token(s: &str) -> Option<CatalogueKind> {
    match s {
        "index" => Some(CatalogueKind::Index),
        "room" => Some(CatalogueKind::Room),
        _ => None,
    }
}
fn positive_id(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok().filter(|n| *n > 0)
}
fn advertised_ids(
    raw: Option<&str>,
    limits: &CatalogueLimits,
) -> Result<Option<Vec<String>>, PlyResultsError> {
    let Some(raw) = raw else { return Ok(None) };
    // This provider field contains a delimited ID sequence, not one text value.
    if raw.is_empty() {
        return Ok(Some(vec![]));
    }
    let mut ids = Vec::new();
    let mut seen = BTreeSet::new();
    for id in raw.split('|') {
        if ids.len() >= limits.max_children || id.len() > limits.max_field_bytes {
            return Err(exceeded());
        }
        let value = positive_id(id).ok_or_else(|| invalid("catalogue_room_ids"))?;
        if !seen.insert(value) {
            return Err(conflict("duplicate_catalogue_room_id"));
        }
        ids.push(id.to_owned());
    }
    Ok(Some(ids))
}

fn equivalent_id(a: &str, b: &str) -> bool {
    a == b
        || positive_id(a)
            .zip(positive_id(b))
            .is_some_and(|(a, b)| a == b)
}
fn equivalent_child(a: &RawIdentity, b: &RawIdentity) -> bool {
    (a.id == b.id
        || a.id
            .as_deref()
            .zip(b.id.as_deref())
            .is_some_and(|(a, b)| equivalent_id(a, b)))
        && a.slug == b.slug
        && a.name == b.name
        && a.start_date == b.start_date
        && a.start_time == b.start_time
        && a.start_at == b.start_at
        && a.end_date == b.end_date
        && a.end_time == b.end_time
        && a.end_at == b.end_at
        && a.status == b.status
        && a.kind_token == b.kind_token
        && a.event_type == b.event_type
        && a.format == b.format
        && a.expected_boards == b.expected_boards
}

fn merge_rooms(
    a: Option<Vec<RawIdentity>>,
    b: Option<Vec<RawIdentity>>,
) -> Result<Option<Vec<RawIdentity>>, PlyResultsError> {
    // Corroborating repetition is harmless; never choose between distinct lists.
    match (a, b) {
        (Some(a), Some(b))
            if a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| equivalent_child(x, y)) =>
        {
            Ok(Some(b))
        }
        (Some(_), Some(_)) => Err(conflict("conflicting_catalogue_membership")),
        (Some(a), None) => Ok(Some(a)),
        (None, b) => Ok(b),
    }
}

/// Classify one caller-supplied JSON Events envelope without reading or interpreting games.
/// Unknown is intentional for unclassified/ambiguous shapes. A room is not a playable round.
pub fn classify_chesscom_catalogue_json(
    bytes: &[u8],
    limits: &CatalogueLimits,
) -> Result<CatalogueObservation, PlyResultsError> {
    if limits.max_children > HARD_MAX_CHILDREN {
        return Err(invalid("catalogue_limits"));
    }
    if bytes.len() > limits.max_json_bytes {
        return Err(exceeded());
    }
    let Object(mut root): Object<RawEnvelope<'_>> = serde_json::from_slice(bytes).map_err(|e| {
        if e.to_string().starts_with("catalogue_child_limit") {
            exceeded()
        } else {
            invalid("invalid_catalogue_json")
        }
    })?;
    let wrapper_count = [
        root.index.is_some(),
        root.room.is_some(),
        root.event.is_some(),
    ]
    .into_iter()
    .filter(|v| *v)
    .count();
    if wrapper_count > 1 {
        return Err(conflict("conflicting_catalogue_wrappers"));
    }
    let (mut entry, scope, mut kind) = if let Some(node) = root.index.take() {
        (*node, CatalogueScope::Detail, CatalogueKind::Index)
    } else if let Some(node) = root.room.take() {
        (*node, CatalogueScope::Detail, CatalogueKind::Room)
    } else if let Some(node) = root.event.take() {
        (*node, CatalogueScope::Summary, CatalogueKind::Unknown)
    } else {
        (
            std::mem::take(&mut root).into_flat()?,
            CatalogueScope::Unspecified,
            CatalogueKind::Unknown,
        )
    };
    // Detail/summary wrapper explicitly owns the entity metadata. Outer
    // status/date/name can describe the response or parent, not the child.
    // Never inherit them. Duplicate matching identity is harmless, but two
    // different explicit source slugs/IDs cannot be reconciled here.
    if wrapper_count == 1 {
        if entry.has_wrapper() {
            return Err(conflict("nested_catalogue_wrappers"));
        }
        if root
            .slug
            .as_ref()
            .zip(entry.slug.as_ref())
            .is_some_and(|(a, b)| a != b)
            || root
                .id
                .as_ref()
                .zip(entry.id.as_ref())
                .is_some_and(|(a, b)| !equivalent_id(a, b))
        {
            return Err(conflict("conflicting_catalogue_identity"));
        }
        for token in [root.kind_token.as_deref(), root.event_type.as_deref()]
            .into_iter()
            .flatten()
        {
            if token.len() > limits.max_field_bytes {
                return Err(exceeded());
            }
            if let Some(observed) = kind_token(token) {
                if kind != CatalogueKind::Unknown && kind != observed {
                    return Err(conflict("conflicting_catalogue_kind"));
                }
                kind = observed;
            }
        }
        entry.rooms = merge_rooms(root.rooms.take(), entry.rooms.take())?;
        entry.room_ids = match (root.room_ids.take(), entry.room_ids.take()) {
            (Some(a), Some(b)) => {
                let left = advertised_ids(Some(&a), limits)?.unwrap_or_default();
                let right = advertised_ids(Some(&b), limits)?.unwrap_or_default();
                if left.len() != right.len()
                    || !left.iter().zip(&right).all(|(a, b)| equivalent_id(a, b))
                {
                    return Err(conflict("conflicting_catalogue_room_ids"));
                }
                Some(b)
            }
            (Some(a), None) => Some(a),
            (None, b) => b,
        };
    }
    for token in [entry.kind_token.as_deref(), entry.event_type.as_deref()]
        .into_iter()
        .flatten()
    {
        if token.len() > limits.max_field_bytes {
            return Err(exceeded());
        }
        if let Some(observed) = kind_token(token) {
            if kind != CatalogueKind::Unknown && kind != observed {
                return Err(conflict("conflicting_catalogue_kind"));
            }
            kind = observed;
        }
    }
    let advertised = advertised_ids(entry.room_ids.as_deref(), limits)?;
    let has_multiple = advertised.as_ref().is_some_and(|ids| ids.len() > 1);
    let has_children = entry.rooms.as_ref().is_some_and(|rooms| !rooms.is_empty());
    if kind == CatalogueKind::Room && (has_children || has_multiple) {
        return Err(conflict("room_claims_catalogue_membership"));
    }
    if kind == CatalogueKind::Unknown && (has_children || has_multiple) {
        kind = CatalogueKind::Index
    }
    let advertised_set = advertised.as_ref().map(|ids| {
        ids.iter()
            .filter_map(|id| positive_id(id))
            .collect::<BTreeSet<_>>()
    });
    // An empty generic rooms member is not collection evidence when the
    // enclosing wrapper explicitly establishes a room.
    let raw_children = if kind == CatalogueKind::Room {
        None
    } else {
        entry.rooms.take()
    };
    let children = if let Some(rows) = raw_children {
        if rows.len() > limits.max_children {
            return Err(exceeded());
        }
        let mut seen_slugs = BTreeSet::new();
        let mut seen_ids = BTreeSet::new();
        let mut children = Vec::with_capacity(rows.len());
        for row in rows {
            let item = project_identity(row, limits, true, true)?
                .ok_or_else(|| invalid("catalogue_child_identity"))?;
            if !seen_slugs.insert(item.slug.clone()) {
                return Err(conflict("duplicate_catalogue_child_slug"));
            }
            if let Some(id) = item.id.as_deref() {
                let key = positive_id(id).map_or_else(|| id.to_owned(), |v| v.to_string());
                if !seen_ids.insert(key) {
                    return Err(conflict("duplicate_catalogue_child_id"));
                }
                if advertised_set
                    .as_ref()
                    .is_some_and(|ids| positive_id(id).is_none_or(|v| !ids.contains(&v)))
                {
                    return Err(conflict("unadvertised_catalogue_child"));
                }
            }
            children.push(item);
        }
        Some(children)
    } else {
        None
    };
    let identity = entry.identity(
        limits,
        kind != CatalogueKind::Unknown,
        kind == CatalogueKind::Room,
    )?;
    if identity
        .as_ref()
        .zip(children.as_ref())
        .is_some_and(|(parent, children)| children.iter().any(|child| child.slug == parent.slug))
    {
        return Err(conflict("self_catalogue_child"));
    }
    Ok(CatalogueObservation {
        provider: crate::tournament::TournamentProvider::ChessCom,
        kind,
        scope,
        identity,
        children,
        advertised_room_ids: advertised,
    })
}
