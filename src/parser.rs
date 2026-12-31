//! Semantic interpretation of chess-results tournament sheets.
//!
//! Operates on normalized 2D cell grids (`&[Vec<String>]`) independent of file I/O
//! or transport. Missing/unavailable values are represented as `None`, distinct from
//! explicit `"0"` values or unplayed pairings.

use crate::error::PlyResultsError;
use crate::types::{
    AmbiguousMatchDiagnostic, BoardColor, BoardPairingRow, CompetitorSchedule, EventKind,
    IndividualPairingRound, IndividualPairingRow, IndividualPairingsTable, MergeReport,
    MetadataEntry, PairingRound, PairingStatus, PairingsTable, ParseWarning, ParsedSheet,
    PlayerHistoryRow, PlayerHistoryTable, RoundScheduleEntry, RoundScheduleTable, SCHEMA_VERSION,
    ScheduleEntry, SheetMetadata, StandingRow, StandingsColumn, StandingsTable, StartingListRow,
    StartingListTable, TableKind, TeamPairingRow, UnmatchedMatchDiagnostic,
};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Role {
    Rank,
    StartNo,
    Name,
    Federation,
    Title,
    Rating,
    FideId,
    ClubOrCity,
    MatchPoints,
    GamePoints,
    Tiebreak(usize),
    Games,
    Plus,
    Equal,
    Minus,
    Ignore,
    Other,
}

/// Normalize a header cell: collapse Unicode whitespace, strip trailing punctuation
/// (`.`, `:`, whitespace), and lowercase.
pub(crate) fn header_key(raw: &str) -> String {
    // One reusable output buffer, no temporary word vector, and no second
    // string allocation for the common ASCII header.
    let mut key = String::new();
    for word in raw.split_whitespace() {
        if !key.is_empty() {
            key.push(' ');
        }
        key.push_str(word);
    }
    let end = key.trim_end_matches(['.', ':', ' ']).len();
    key.truncate(end);
    if key.is_ascii() {
        key.make_ascii_lowercase();
        key
    } else {
        // Preserve Rust's contextual Unicode lowercasing semantics.
        key.to_lowercase()
    }
}

fn non_empty_opt(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn cell_at(row: &[String], index: usize) -> String {
    row.get(index)
        .map(|cell| cell.trim().to_string())
        .unwrap_or_default()
}

fn cell_opt(row: &[String], index: usize) -> Option<String> {
    row.get(index).and_then(|cell| non_empty_opt(cell))
}

fn is_team_name_header(key: &str) -> bool {
    matches!(
        key,
        "team"
            | "mannschaft"
            | "equipo"
            | "équipe"
            | "equipe"
            | "squadra"
            | "drużyna"
            | "druzyna"
            | "команда"
            | "קבוצה"
            | "lag"
            | "csapat"
    )
}

fn is_player_name_header(key: &str) -> bool {
    matches!(
        key,
        "name"
            | "player"
            | "spieler"
            | "nombre"
            | "nom"
            | "nome"
            | "naam"
            | "nazwisko"
            | "игрок"
            | "имя"
            | "שם"
            | "játékos"
            | "speler"
    )
}

fn classify_header(key: &str) -> Role {
    match key {
        "rk" | "rank" | "rg" | "rang" | "pl" | "place" | "pos" | "puesto" | "место" | "м"
        | "дип" | "מקום" | "miejsce" => Role::Rank,
        k if is_team_name_header(k) || is_player_name_header(k) => Role::Name,
        "fed" | "federation" | "fédération" | "land" | "féd" | "фед" | "מדינה" | "па" | "país"
        | "pais" | "nat" => Role::Federation,
        "title" | "tit" | "titel" | "título" | "titulo" | "зван" | "звание" | "תואר" => {
            Role::Title
        }
        "mp"
        | "match points"
        | "matchpoints"
        | "match pts"
        | "mannschaftspunkte"
        | "mpkt"
        | "pm"
        | "командные очки" => Role::MatchPoints,
        "pts" | "points" | "gp" | "game points" | "gamepoints" | "ptos" | "punkte"
        | "brettpunkte" | "pkt" | "очки" | "נקודות" | "p" => Role::GamePoints,
        "games" | "spiele" | "anz" | "partidas" | "partien" | "parties" | "игры" | "משחקים" => {
            Role::Games
        }
        "+" | "w" | "won" | "g" | "v" => Role::Plus,
        "=" | "d" | "draw" | "drawn" | "r" | "n" => Role::Equal,
        "-" | "l" | "lost" => Role::Minus,
        "rtg" | "elo" | "rating" | "dwz" | "fide rtg" | "elointern" | "rtgi" | "rtgn"
        | "fide-elo" | "рейтинг" | "מד כושר" | "elofide" => Role::Rating,
        "sno" | "no" | "nr" | "start no" | "startnr" | "snr" | "stno" | "no.ini" | "no. ini"
        | "n°" | "№" | "номер" | "מס" => Role::StartNo,
        "fideid" | "fide id" | "fide-id" | "fide-nr" => Role::FideId,
        "club/city"
        | "club"
        | "verein"
        | "verein/ort"
        | "club/ort"
        | "ort"
        | "stadt"
        | "клуб/город"
        | "клуб"
        | "מועדון" => Role::ClubOrCity,
        "" => Role::Ignore,
        _ => {
            let tb_rest = key
                .strip_prefix("tb")
                .or_else(|| key.strip_prefix("wtg"))
                .or_else(|| key.strip_prefix("desempate"))
                .or_else(|| key.strip_prefix("des"));
            match tb_rest.and_then(|rest| rest.trim().parse::<usize>().ok()) {
                Some(number) => Role::Tiebreak(number),
                None => Role::Other,
            }
        }
    }
}

/// Rows that mark the published footer below a standings or starting-list table.
fn is_footer_row(row: &[String]) -> bool {
    let Some(first) = row
        .iter()
        .map(|cell| cell.trim())
        .find(|cell| !cell.is_empty())
    else {
        return false;
    };
    // Every admitted footer prefix begins with a letter, never an ASCII
    // digit. Ranked/starting-number rows are the overwhelmingly common path.
    if first.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        return false;
    }
    let key = first.to_lowercase();
    key.starts_with("annotation")
        || key.starts_with("tie break")
        || key.starts_with("anmerkung")
        || key.starts_with("anotación")
        || key.starts_with("anotacion")
        || key.starts_with("wertung")
        || key.starts_with("wtg")
        || key.starts_with("desempate")
        || key.starts_with("you find all details")
        || key.starts_with("sie finden alle details")
        || key.starts_with("encontrará todos los detalles")
        || key.starts_with("chess-tournament-results-server")
        || key.starts_with("der schachturnier-ergebnis-server")
        || key.starts_with("servidor de resultados")
        || key.starts_with("alle details zu diesem turnier")
        || key.starts_with("vous trouverez tous les détails")
}

/// Extract round number, label, and optional date/time from a single-cell round heading.
///
/// Examples:
/// - `Round 1 on 2026/09/11 at 15:00` -> `("1", label, Some("2026/09/11"), Some("15:00"))`
/// - `Runde 3 am 2026/05/01 um 14:00` -> `("3", label, Some("2026/05/01"), Some("14:00"))`
/// - `Ronda 2`, `Ronde 4`, `Тур 5`, `סיבוב 2`
pub(crate) fn parse_round_heading_details(
    row: &[String],
) -> Option<(String, String, Option<String>, Option<String>)> {
    let mut filled = row
        .iter()
        .map(|cell| cell.trim())
        .filter(|cell| !cell.is_empty());
    let label = filled.next()?;
    if filled.next().is_some() {
        return None;
    }
    let lower = label.to_lowercase();
    let rest = [
        "round",
        "runde",
        "ronda",
        "ronde",
        "turno",
        "runda",
        "тур",
        "סיבוב",
        "rd.",
        "rd",
    ]
    .iter()
    .find_map(|prefix| {
        lower.strip_prefix(prefix).filter(|after| {
            after
                .chars()
                .next()
                .is_some_and(|ch| ch.is_whitespace() || ch.is_ascii_digit() || ch == '.')
        })
    })?
    .trim_start_matches(['.', ' ', '\u{00A0}']);

    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }

    let (date, time) = extract_date_and_time(label);
    Some((digits, label.to_string(), date, time))
}

fn extract_date_and_time(text: &str) -> (Option<String>, Option<String>) {
    let mut date = None;
    let mut time = None;
    for token in text.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '.'));
        if date.is_none() && looks_like_date(cleaned) {
            date = Some(cleaned.to_string());
        } else if time.is_none() && looks_like_time(cleaned) {
            time = Some(cleaned.to_string());
        }
    }
    (date, time)
}

fn looks_like_date(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() == 10 {
        let sep = bytes[4];
        if (sep == b'/' || sep == b'-' || sep == b'.')
            && bytes[7] == sep
            && bytes[0..4].iter().all(u8::is_ascii_digit)
            && bytes[5..7].iter().all(u8::is_ascii_digit)
            && bytes[8..10].iter().all(u8::is_ascii_digit)
        {
            return true;
        }
        let sep2 = bytes[2];
        if (sep2 == b'.' || sep2 == b'/' || sep2 == b'-')
            && bytes[5] == sep2
            && bytes[0..2].iter().all(u8::is_ascii_digit)
            && bytes[3..5].iter().all(u8::is_ascii_digit)
            && bytes[6..10].iter().all(u8::is_ascii_digit)
        {
            return true;
        }
    }
    false
}

fn looks_like_time(token: &str) -> bool {
    let bytes = token.as_bytes();
    if bytes.len() == 5
        && bytes[2] == b':'
        && bytes[0..2].iter().all(u8::is_ascii_digit)
        && bytes[3..5].iter().all(u8::is_ascii_digit)
    {
        return true;
    }
    if bytes.len() == 8
        && bytes[2] == b':'
        && bytes[5] == b':'
        && bytes[0..2].iter().all(u8::is_ascii_digit)
        && bytes[3..5].iter().all(u8::is_ascii_digit)
        && bytes[6..8].iter().all(u8::is_ascii_digit)
    {
        return true;
    }
    false
}

fn extract_sheet_metadata(rows: &[Vec<String>], limit_row: usize) -> SheetMetadata {
    let mut meta = SheetMetadata::default();
    let end = limit_row.min(rows.len());
    for (idx, row) in rows[..end].iter().enumerate() {
        let filled: Vec<&String> = row.iter().filter(|c| !c.trim().is_empty()).collect();
        if filled.len() != 1 {
            continue;
        }
        let line = filled[0].trim();
        let lower = line.to_lowercase();
        if lower.starts_with("from the tournament-database")
            || lower.starts_with("aus der turnierdatenbank")
            || lower.starts_with("de la base de datos de torneos")
            || parse_round_heading_details(row).is_some()
        {
            continue;
        }
        if let Some(rest) = lower
            .strip_prefix("last update")
            .or_else(|| lower.strip_prefix("letzte aktualisierung"))
            .or_else(|| lower.strip_prefix("die seite wurde zuletzt aktualisiert am"))
            .or_else(|| lower.strip_prefix("última actualización"))
            .or_else(|| lower.strip_prefix("ultima actualizacion"))
        {
            let value = line[line.len() - rest.len()..].trim();
            if !value.is_empty() {
                meta.last_update = Some(value.to_string());
            }
            continue;
        }
        if let Some((raw_label, raw_val)) = line.split_once(':') {
            let label = raw_label.trim();
            let val = raw_val.trim();
            if val.is_empty() {
                continue;
            }
            let key = label.to_lowercase();
            if key.starts_with("organizer") || key.starts_with("veranstalter") {
                meta.organizer = Some(val.to_string());
            } else if key == "federation" || key == "föderation" || key == "verband" {
                meta.federation = Some(val.to_string());
            } else if key.starts_with("chief arbiter") || key.starts_with("hauptschiedsrichter") {
                meta.chief_arbiter = Some(val.to_string());
            } else if key.starts_with("time control") || key.starts_with("bedenkzeit") {
                meta.time_control = Some(val.to_string());
            } else if key == "location" || key == "ort" || key == "spielort" {
                meta.location = Some(val.to_string());
            } else if key.starts_with("number of rounds") || key.starts_with("rundenanzahl") {
                meta.rounds_count = Some(val.to_string());
            } else if key.starts_with("tournament type") || key.starts_with("turnierart") {
                meta.tournament_type = Some(val.to_string());
            } else if key == "date" || key == "datum" {
                meta.date = Some(val.to_string());
            } else if key.starts_with("fide-event-id") || key == "fide event id" {
                meta.fide_event_id = Some(val.to_string());
            } else {
                meta.extra.push(MetadataEntry {
                    label: label.to_string(),
                    value: val.to_string(),
                });
            }
        } else if idx <= 3 && meta.tournament_name.is_none() {
            meta.tournament_name = Some(line.to_string());
        }
    }
    meta
}

fn is_banner_or_timestamp_line(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    lower.starts_with("from the tournament-database")
        || lower.starts_with("aus der turnierdatenbank")
        || lower.starts_with("de la base de datos de torneos")
        || lower.starts_with("last update")
        || lower.starts_with("letzte aktualisierung")
        || lower.starts_with("die seite wurde zuletzt aktualisiert")
        || lower.starts_with("última actualización")
        || lower.starts_with("ultima actualizacion")
}

fn sheet_title(rows: &[Vec<String>], header_pos: usize) -> Option<String> {
    for row in rows[..header_pos.min(rows.len())].iter().rev() {
        let filled: Vec<&String> = row.iter().filter(|cell| !cell.trim().is_empty()).collect();
        if filled.len() == 1 && parse_round_heading_details(row).is_none() {
            let candidate = filled[0].trim();
            if !candidate.is_empty() && !is_banner_or_timestamp_line(candidate) {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

fn tiebreak_meanings(rows: &[Vec<String>]) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    for row in rows {
        let Some(cell) = row.iter().find(|cell| !cell.trim().is_empty()) else {
            continue;
        };
        let text = cell.trim();
        if text.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            continue;
        }
        let lower = text.to_lowercase();
        let Some(rest) = lower
            .strip_prefix("tie break")
            .or_else(|| lower.strip_prefix("tiebreak"))
            .or_else(|| lower.strip_prefix("wertung"))
            .or_else(|| lower.strip_prefix("wtg"))
            .or_else(|| lower.strip_prefix("desempate"))
        else {
            continue;
        };
        let rest = rest.trim_start();
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let Ok(number) = rest[..digits].parse::<usize>() else {
            continue;
        };
        if let Some((_, meaning)) = text.split_once(':') {
            let trimmed = meaning.trim();
            if !trimmed.is_empty() {
                out.insert(number, trimmed.to_string());
            }
        }
    }
    out
}

fn annotated_role(meaning: &str) -> Option<Role> {
    let lower = meaning.trim().to_lowercase();
    if lower.starts_with("matchpoint")
        || lower.starts_with("match point")
        || lower.starts_with("matchpunkte")
        || lower.starts_with("mannschaftspunkt")
    {
        return Some(Role::MatchPoints);
    }
    if lower.contains("game-point")
        || lower.contains("game point")
        || lower.starts_with("brettpunkte")
        || lower.starts_with("spielepunkte")
        || lower.starts_with("partienpunkte")
    {
        return Some(Role::GamePoints);
    }
    None
}

fn skill_title(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if !trimmed.is_empty()
        && trimmed.len() <= 8
        && trimmed.chars().any(char::is_alphabetic)
        && trimmed
            .chars()
            .all(|c| c.is_alphanumeric() || c == '+' || c == '-')
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

fn column_for(
    role: &Role,
    index: usize,
    header_label: &str,
    meanings: &HashMap<usize, String>,
) -> Option<StandingsColumn> {
    let (key, meaning) = match role {
        Role::Rank
        | Role::StartNo
        | Role::Name
        | Role::Federation
        | Role::Title
        | Role::Ignore
        | Role::MatchPoints
        | Role::GamePoints => return None,
        Role::Tiebreak(number) => (format!("tb{number}"), meanings.get(number).cloned()),
        Role::Games => ("games".to_string(), None),
        Role::Plus => ("plus".to_string(), None),
        Role::Equal => ("equal".to_string(), None),
        Role::Minus => ("minus".to_string(), None),
        Role::Rating => ("rtg".to_string(), None),
        Role::FideId => ("fide_id".to_string(), None),
        Role::ClubOrCity => ("club".to_string(), None),
        Role::Other => (format!("extra{index}"), None),
    };
    Some(StandingsColumn {
        key,
        label: header_label.trim().to_string(),
        meaning,
    })
}

/// Observed provider layout for bilingual team names: two adjacent team
/// columns. Never guess that a mixed team/player column pair is bilingual.
fn is_adjacent_bilingual_pair(indices: &[usize], keys: &[String]) -> bool {
    indices.len() == 2
        && indices[1] == indices[0] + 1
        && indices.iter().all(|i| is_team_name_header(&keys[*i]))
}

struct StandingsHeader {
    pos: usize,
    keys: Vec<String>,
    roles: Vec<Role>,
    name_indices: Vec<usize>,
}

fn find_standings_header(rows: &[Vec<String>]) -> Option<StandingsHeader> {
    rows.iter().enumerate().find_map(|(pos, row)| {
        let keys: Vec<String> = row.iter().map(|cell| header_key(cell)).collect();
        let roles: Vec<Role> = keys.iter().map(|key| classify_header(key)).collect();
        let name_indices: Vec<usize> = roles
            .iter()
            .enumerate()
            .filter_map(|(i, r)| (*r == Role::Name).then_some(i))
            .collect();
        if roles.contains(&Role::Rank)
            && (name_indices.len() == 1 || is_adjacent_bilingual_pair(&name_indices, &keys))
        {
            Some(StandingsHeader {
                pos,
                keys,
                roles,
                name_indices,
            })
        } else {
            None
        }
    })
}

/// Move a cell from an owned, decoded row when it is already trimmed; the
/// public borrowed-grid path keeps its original cloning and trimming rules.
fn take_standings_cell(row: &mut Cow<'_, [String]>, index: usize) -> Option<String> {
    match row {
        Cow::Borrowed(cells) => cell_opt(cells, index),
        Cow::Owned(cells) => {
            let value = cells.get_mut(index)?;
            let trimmed = value.trim();
            if trimmed.is_empty() {
                None
            } else if trimmed.len() == value.len() {
                Some(std::mem::take(value))
            } else {
                Some(trimmed.to_owned())
            }
        }
    }
}

/// Parse a team or individual standings sheet ('art=0' team or 'art=1' ranking).
///
/// Rejects unrecognized or genuinely ambiguous headers with [crate::ErrorCode::ShapeChanged].
pub fn parse_standings_sheet(rows: &[Vec<String>]) -> Result<StandingsTable, PlyResultsError> {
    parse_standings_cow(Cow::Borrowed(rows), None)
}

pub(crate) fn parse_standings_sheet_owned(
    rows: Vec<Vec<String>>,
) -> Result<StandingsTable, PlyResultsError> {
    parse_standings_cow(Cow::Owned(rows), None)
}

fn parse_standings_cow(
    mut rows: Cow<'_, [Vec<String>]>,
    header: Option<StandingsHeader>,
) -> Result<StandingsTable, PlyResultsError> {
    let StandingsHeader {
        pos: header_pos,
        keys,
        roles,
        name_indices,
    } = header
        .or_else(|| find_standings_header(&rows))
        .ok_or_else(|| {
            PlyResultsError::shape_changed(
                "standings table header not recognized (requires rank and single name/team column)",
                "standings_header_not_found",
            )
        })?;
    let header = &rows[header_pos];
    let name_idx = name_indices[0];
    let secondary_name_idx = (name_indices.len() == 2).then(|| name_indices[1]);

    let kind = if is_team_name_header(&keys[name_idx]) {
        EventKind::Team
    } else {
        EventKind::Player
    };

    let rank_idx = roles.iter().position(|role| *role == Role::Rank);
    let start_no_idx = roles.iter().position(|role| *role == Role::StartNo);
    let fed_idx = roles.iter().position(|role| *role == Role::Federation);
    let rtg_idx = roles.iter().position(|role| *role == Role::Rating);
    let fide_id_idx = roles.iter().position(|role| *role == Role::FideId);
    let club_idx = roles.iter().position(|role| *role == Role::ClubOrCity);
    let explicit_title_idx = roles.iter().position(|role| *role == Role::Title);
    let meanings = tiebreak_meanings(&rows);

    let mut mp_idx = roles.iter().position(|role| *role == Role::MatchPoints);
    let mut gp_idx = roles.iter().position(|role| *role == Role::GamePoints);
    let mut mp_meaning = None;
    let mut gp_meaning = None;
    for (index, role) in roles.iter().enumerate() {
        let Role::Tiebreak(number) = role else {
            continue;
        };
        let Some(meaning) = meanings.get(number) else {
            continue;
        };
        match annotated_role(meaning) {
            Some(Role::MatchPoints) if mp_idx.is_none() => {
                mp_idx = Some(index);
                mp_meaning = Some(meaning.clone());
            }
            Some(Role::GamePoints) if gp_idx.is_none() => {
                gp_idx = Some(index);
                gp_meaning = Some(meaning.clone());
            }
            _ => {}
        }
    }

    let mut columns = Vec::new();
    let mut column_indices = Vec::new();
    for (index, role) in roles.iter().enumerate() {
        if Some(index) == mp_idx || Some(index) == gp_idx {
            continue;
        }
        if Some(index) == secondary_name_idx {
            columns.push(StandingsColumn {
                key: format!("extra{index}"),
                label: header[index].trim().to_string(),
                meaning: None,
            });
            column_indices.push(index);
            continue;
        }
        if let Some(mut column) = column_for(role, index, &header[index], &meanings) {
            // Several providers publish Rtg, RtgI and RtgN together. Preserve
            // each value under a distinct stable key, never duplicate `rtg`.
            if columns.iter().any(|c| c.key == column.key) {
                column.key = format!("extra{index}");
            }
            columns.push(column);
            column_indices.push(index);
        }
    }

    let title_column = explicit_title_idx.or_else(|| {
        if kind == EventKind::Player && name_idx > 0 && keys[name_idx - 1].is_empty() {
            Some(name_idx - 1)
        } else {
            None
        }
    });

    // Compute sheet metadata and annotations before consuming any row.
    let title = sheet_title(&rows, header_pos);
    let metadata = extract_sheet_metadata(&rows, header_pos);
    // Limit speculative reservation even when a huge sheet consists of empty
    // rows or annotations. The remaining decoded grid already passed limits.
    let mut out_rows: Vec<StandingRow> = Vec::with_capacity((rows.len() - header_pos - 1).min(128));
    let mut prev_inherited = false;

    for ix in header_pos + 1..rows.len() {
        if is_footer_row(&rows[ix]) {
            break;
        }
        let mut row = match &mut rows {
            Cow::Borrowed(cells) => Cow::Borrowed(cells[ix].as_slice()),
            Cow::Owned(cells) => Cow::Owned(std::mem::take(&mut cells[ix])),
        };
        // Secondary bilingual name is also explicitly retained as a column,
        // so duplicate only that fallback and the required redundant fields.
        let Some(name) = take_standings_cell(&mut row, name_idx)
            .or_else(|| secondary_name_idx.and_then(|i| cell_opt(&row, i)))
        else {
            continue;
        };
        let raw_rank = rank_idx.and_then(|index| take_standings_cell(&mut row, index));
        let (rank, inherited) = match raw_rank {
            Some(r) => {
                prev_inherited = false;
                (Some(r), false)
            }
            None => {
                let inherited_rank = out_rows.last().and_then(|prev| prev.rank.clone());
                if inherited_rank.is_some() {
                    if !prev_inherited && let Some(prev) = out_rows.last_mut() {
                        let prev_row: &mut StandingRow = prev;
                        prev_row.rank_shared = true;
                    }
                    prev_inherited = true;
                    (inherited_rank, true)
                } else {
                    (None, false)
                }
            }
        };

        out_rows.push(StandingRow {
            rank,
            rank_shared: inherited,
            start_no: start_no_idx.and_then(|index| take_standings_cell(&mut row, index)),
            name,
            federation: fed_idx.and_then(|index| take_standings_cell(&mut row, index)),
            title: title_column
                .and_then(|index| row.get(index))
                .and_then(|value| skill_title(value.trim())),
            rating: rtg_idx.and_then(|index| cell_opt(&row, index)),
            fide_id: fide_id_idx.and_then(|index| cell_opt(&row, index)),
            club_or_city: club_idx.and_then(|index| cell_opt(&row, index)),
            match_points: mp_idx.and_then(|index| take_standings_cell(&mut row, index)),
            game_points: gp_idx.and_then(|index| take_standings_cell(&mut row, index)),
            values: column_indices
                .iter()
                .map(|index| take_standings_cell(&mut row, *index))
                .collect(),
        });
    }

    // Also mark adjacent rows that explicitly printed the same rank string as shared.
    for i in 1..out_rows.len() {
        if out_rows[i].rank.is_some() && out_rows[i].rank == out_rows[i - 1].rank {
            out_rows[i - 1].rank_shared = true;
            out_rows[i].rank_shared = true;
        }
    }

    if out_rows.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "standings table header found but contains no competitor rows",
            "empty_standings_rows",
        ));
    }

    Ok(StandingsTable {
        schema_version: SCHEMA_VERSION,
        kind,
        title,
        metadata,
        match_points_meaning: mp_meaning,
        game_points_meaning: gp_meaning,
        columns,
        rows: out_rows,
        warnings: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Starting list (`art=0` starting rank)
// ---------------------------------------------------------------------------

fn find_starting_list_header(rows: &[Vec<String>]) -> Option<usize> {
    rows.iter().position(|row| {
        let roles: Vec<Role> = row
            .iter()
            .map(|cell| classify_header(&header_key(cell)))
            .collect();
        let name_count = roles.iter().filter(|r| **r == Role::Name).count();
        let has_points = roles
            .iter()
            .any(|r| matches!(r, Role::GamePoints | Role::MatchPoints | Role::Tiebreak(_)));
        roles.contains(&Role::StartNo)
            && name_count == 1
            && !roles.contains(&Role::Rank)
            && !has_points
    })
}

/// Parse a starting rank list (`art=0`) for individual or team events.
pub fn parse_starting_list_sheet(
    rows: &[Vec<String>],
) -> Result<StartingListTable, PlyResultsError> {
    let header_pos = find_starting_list_header(rows).ok_or_else(|| {
        PlyResultsError::shape_changed(
            "starting list header not recognized (requires start number and single name/team column without rank/points)",
            "starting_list_header_not_found",
        )
    })?;
    let header = &rows[header_pos];
    let keys: Vec<String> = header.iter().map(|cell| header_key(cell)).collect();
    let roles: Vec<Role> = keys.iter().map(|key| classify_header(key)).collect();

    let name_idx = roles
        .iter()
        .position(|role| *role == Role::Name)
        .ok_or_else(|| {
            PlyResultsError::shape_changed(
                "starting list has no name/team column",
                "starting_list_no_name",
            )
        })?;
    let kind = if is_team_name_header(&keys[name_idx]) {
        EventKind::Team
    } else {
        EventKind::Player
    };
    let start_no_idx = roles.iter().position(|role| *role == Role::StartNo);
    let fed_idx = roles.iter().position(|role| *role == Role::Federation);
    let rtg_idx = roles.iter().position(|role| *role == Role::Rating);
    let fide_id_idx = roles.iter().position(|role| *role == Role::FideId);
    let club_idx = roles.iter().position(|role| *role == Role::ClubOrCity);
    let explicit_title_idx = roles.iter().position(|role| *role == Role::Title);
    let title_column = explicit_title_idx.or_else(|| {
        if kind == EventKind::Player && name_idx > 0 && keys[name_idx - 1].is_empty() {
            Some(name_idx - 1)
        } else {
            None
        }
    });

    let empty_meanings = HashMap::new();
    let mut columns = Vec::new();
    let mut column_indices = Vec::new();
    for (index, role) in roles.iter().enumerate() {
        if matches!(
            role,
            Role::StartNo | Role::Name | Role::Federation | Role::Title | Role::Ignore
        ) || Some(index) == rtg_idx
            || Some(index) == fide_id_idx
            || Some(index) == club_idx
        {
            continue;
        }
        if let Some(mut column) = column_for(role, index, &header[index], &empty_meanings) {
            if matches!(role, Role::Rating | Role::FideId | Role::ClubOrCity)
                || columns
                    .iter()
                    .any(|c: &StandingsColumn| c.key == column.key)
            {
                column.key = format!("extra{index}");
            }
            columns.push(column);
            column_indices.push(index);
        }
    }

    let mut out_rows = Vec::new();
    for row in rows.iter().skip(header_pos + 1) {
        if is_footer_row(row) {
            break;
        }
        let Some(name) = cell_opt(row, name_idx) else {
            continue;
        };
        out_rows.push(StartingListRow {
            start_no: start_no_idx.and_then(|i| cell_opt(row, i)),
            name,
            title: title_column.and_then(|i| skill_title(&cell_at(row, i))),
            federation: fed_idx.and_then(|i| cell_opt(row, i)),
            rating: rtg_idx.and_then(|i| cell_opt(row, i)),
            fide_id: fide_id_idx.and_then(|i| cell_opt(row, i)),
            club_or_city: club_idx.and_then(|i| cell_opt(row, i)),
            values: column_indices.iter().map(|i| cell_opt(row, *i)).collect(),
        });
    }

    if out_rows.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "starting list header found but contains no rows",
            "empty_starting_list_rows",
        ));
    }

    Ok(StartingListTable {
        schema_version: SCHEMA_VERSION,
        kind,
        title: sheet_title(rows, header_pos),
        metadata: extract_sheet_metadata(rows, header_pos),
        columns,
        rows: out_rows,
        warnings: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Name normalization & result status helpers
// ---------------------------------------------------------------------------

/// Strip trailing arbiter markers (` *)`, ` *`) and federation suffixes (` (POL)`)
/// from a team name while preserving team numbers (`Uzbekistan 2`) and non-FED
/// parentheticals (`Korea (South)`).
#[must_use]
pub fn clean_team_name(raw: &str) -> String {
    let (clean, _) = split_team_name_and_federation(raw);
    clean
}

fn split_team_name_and_federation(raw: &str) -> (String, Option<String>) {
    let mut name = raw.trim().to_string();
    for marker in [" *)", " *"] {
        if let Some(stripped) = name.strip_suffix(marker) {
            name = stripped.trim_end().to_string();
        }
    }
    let mut fed = None;
    if name.ends_with(')')
        && let Some(open) = name.rfind(" (")
    {
        let inner = &name[open + 2..name.len() - 1];
        if !inner.is_empty() && inner.len() <= 4 && inner.chars().all(|c| c.is_ascii_uppercase()) {
            fed = Some(inner.to_string());
            name = name[..open].trim_end().to_string();
        }
    }
    (name, fed)
}

fn clean_player_name_and_color(raw: &str) -> (String, BoardColor) {
    let s = raw.trim();
    if let Some(rest) = s.strip_suffix("(w)").or_else(|| s.strip_suffix("(W)")) {
        (rest.trim().to_string(), BoardColor::White)
    } else if let Some(rest) = s.strip_suffix("(b)").or_else(|| s.strip_suffix("(B)")) {
        (rest.trim().to_string(), BoardColor::Black)
    } else {
        (s.to_string(), BoardColor::Unknown)
    }
}

fn is_bye_label(raw: &str) -> bool {
    let key = raw.trim().to_lowercase();
    matches!(
        key.as_str(),
        "bye" | "spielfrei" | "exempt" | "descansa" | "חופשי"
    )
}

fn is_unpaired_label(raw: &str) -> bool {
    matches!(
        raw.trim().to_lowercase().as_str(),
        "not paired" | "nicht gepaart" | "без пары"
    )
}

fn is_nonparticipant_label(raw: &str) -> bool {
    is_unpaired_label(raw) || is_bye_label(raw)
}

fn classify_pairing_status(opponent: Option<&str>, result: Option<&str>) -> PairingStatus {
    let Some(opponent) = opponent.filter(|s| !s.trim().is_empty()) else {
        return PairingStatus::Unknown;
    };
    if is_unpaired_label(opponent) {
        return PairingStatus::Unpaired;
    }
    if is_bye_label(opponent) {
        return PairingStatus::Bye;
    }
    let Some(res) = result.map(str::trim).filter(|r| !r.is_empty()) else {
        return PairingStatus::Unplayed;
    };
    let lower = res.to_lowercase();
    if lower == "-" || lower == "- : -" || lower == "- - -" || lower == ":" || lower == "?" {
        return PairingStatus::Unplayed;
    }
    if lower.contains('+')
        || lower.contains("1f")
        || lower.contains("0f")
        || lower.contains("forfeit")
        || lower == "- : -"
    {
        return PairingStatus::Forfeit;
    }
    PairingStatus::Played
}

fn is_result_header(key: &str) -> bool {
    key.starts_with("res")
        || key.starts_with("erg")
        || key == "рез"
        || key == "результат"
        || key == "תוצאה"
}

// ---------------------------------------------------------------------------
// Team pairings (`art=2`, all rounds in one sheet)
// ---------------------------------------------------------------------------

struct TeamPairingColumns {
    board_idx: usize,
    white_team_idx: usize,
    white_team_alt_idx: Option<usize>,
    black_team_idx: usize,
    black_team_alt_idx: Option<usize>,
    white_sno_idx: Option<usize>,
    black_sno_idx: Option<usize>,
    white_fed_idx: Option<usize>,
    black_fed_idx: Option<usize>,
    white_pts_idx: Option<usize>,
    black_pts_idx: Option<usize>,
    white_mp_idx: Option<usize>,
    black_mp_idx: Option<usize>,
    white_res_idx: Option<usize>,
    black_res_idx: Option<usize>,
    single_res_idx: Option<usize>,
}

fn detect_team_pairing_columns(row: &[String]) -> Option<TeamPairingColumns> {
    let keys: Vec<String> = row.iter().map(|cell| header_key(cell)).collect();
    let team_cols: Vec<usize> = keys
        .iter()
        .enumerate()
        .filter_map(|(i, k)| is_team_name_header(k).then_some(i))
        .collect();
    let (white_team_idx, white_team_alt_idx, black_team_idx, black_team_alt_idx) =
        if team_cols.len() == 2 {
            (team_cols[0], None, team_cols[1], None)
        } else if team_cols.len() == 4
            && team_cols[1] == team_cols[0] + 1
            && team_cols[3] == team_cols[2] + 1
        {
            (
                team_cols[1],
                Some(team_cols[0]),
                team_cols[2],
                Some(team_cols[3]),
            )
        } else {
            return None;
        };
    if black_team_idx <= white_team_idx + 1 {
        return None;
    }

    let res_cols: Vec<usize> = keys
        .iter()
        .enumerate()
        .filter_map(|(i, k)| is_result_header(k).then_some(i))
        .collect();
    if res_cols.is_empty() {
        return None;
    }

    let mid = (white_team_idx + black_team_idx) / 2;
    let (white_res_idx, black_res_idx, single_res_idx) = if res_cols.len() >= 2 {
        (Some(res_cols[0]), Some(*res_cols.last().unwrap()), None)
    } else {
        (None, None, Some(res_cols[0]))
    };

    let find_left = |pred: &dyn Fn(&str) -> bool| -> Option<usize> {
        keys[..=mid.min(keys.len().saturating_sub(1))]
            .iter()
            .enumerate()
            .find_map(|(i, k)| pred(k).then_some(i))
    };
    let find_right = |pred: &dyn Fn(&str) -> bool| -> Option<usize> {
        keys.iter()
            .enumerate()
            .skip(mid + 1)
            .find_map(|(i, k)| pred(k).then_some(i))
    };

    let is_pts = |k: &str| matches!(classify_header(k), Role::GamePoints);
    let is_mp = |k: &str| matches!(classify_header(k), Role::MatchPoints);
    let is_fed = |k: &str| matches!(classify_header(k), Role::Federation);
    let is_sno = |k: &str| matches!(classify_header(k), Role::StartNo);

    let board_idx = keys
        .iter()
        .position(|k| {
            matches!(
                k.as_str(),
                "no" | "bo" | "br" | "nr" | "board" | "tisch" | "№"
            )
        })
        .unwrap_or(0);

    let left_team_start = white_team_alt_idx.unwrap_or(white_team_idx);
    let right_team_end = black_team_alt_idx.unwrap_or(black_team_idx);
    let white_sno_idx = keys[..left_team_start]
        .iter()
        .enumerate()
        .skip(board_idx + 1)
        .find_map(|(i, k)| is_sno(k).then_some(i));
    let black_sno_idx = keys
        .iter()
        .enumerate()
        .skip(right_team_end + 1)
        .find_map(|(i, k)| is_sno(k).then_some(i));

    Some(TeamPairingColumns {
        board_idx,
        white_team_idx,
        white_team_alt_idx,
        black_team_idx,
        black_team_alt_idx,
        white_sno_idx,
        black_sno_idx,
        white_fed_idx: find_left(&is_fed),
        black_fed_idx: find_right(&is_fed),
        white_pts_idx: find_left(&is_pts),
        black_pts_idx: find_right(&is_pts),
        white_mp_idx: find_left(&is_mp),
        black_mp_idx: find_right(&is_mp),
        white_res_idx,
        black_res_idx,
        single_res_idx,
    })
}

fn find_team_pairing_header(rows: &[Vec<String>]) -> Option<(usize, TeamPairingColumns)> {
    rows.iter()
        .enumerate()
        .find_map(|(idx, row)| detect_team_pairing_columns(row).map(|cols| (idx, cols)))
}

fn parse_team_pairing_row(row: &[String], cols: &TeamPairingColumns) -> Option<TeamPairingRow> {
    let board = cell_at(row, cols.board_idx);
    if board.parse::<u32>().is_err() {
        return None;
    }
    let white_raw = cell_opt(row, cols.white_team_idx)
        .or_else(|| cols.white_team_alt_idx.and_then(|i| cell_opt(row, i)))
        .unwrap_or_default();
    let black_raw = cell_opt(row, cols.black_team_idx)
        .or_else(|| cols.black_team_alt_idx.and_then(|i| cell_opt(row, i)))
        .unwrap_or_default();
    let (white_team, white_fed_suffix) = split_team_name_and_federation(&white_raw);
    let (black_team, black_fed_suffix) = split_team_name_and_federation(&black_raw);
    if white_team.is_empty() || black_team.is_empty() {
        return None;
    }

    let result = match (cols.white_res_idx, cols.black_res_idx, cols.single_res_idx) {
        (Some(wr), Some(br), _) => match (cell_opt(row, wr), cell_opt(row, br)) {
            (Some(w), Some(b)) => Some(format!("{w} : {b}")),
            _ => None,
        },
        (_, _, Some(sr)) => cell_opt(row, sr),
        _ => None,
    };

    let status = classify_pairing_status(Some(black_team.as_str()), result.as_deref());
    let final_result = if status == PairingStatus::Unplayed {
        None
    } else {
        result
    };

    Some(TeamPairingRow {
        board,
        white_team,
        white_team_raw: white_raw,
        white_federation: cols
            .white_fed_idx
            .and_then(|i| cell_opt(row, i))
            .or(white_fed_suffix),
        white_start_no: cols.white_sno_idx.and_then(|i| cell_opt(row, i)),
        black_team,
        black_team_raw: black_raw,
        black_federation: cols
            .black_fed_idx
            .and_then(|i| cell_opt(row, i))
            .or(black_fed_suffix),
        black_start_no: cols.black_sno_idx.and_then(|i| cell_opt(row, i)),
        white_mp: cols.white_mp_idx.and_then(|i| cell_opt(row, i)),
        black_mp: cols.black_mp_idx.and_then(|i| cell_opt(row, i)),
        white_pts: cols.white_pts_idx.and_then(|i| cell_opt(row, i)),
        black_pts: cols.black_pts_idx.and_then(|i| cell_opt(row, i)),
        result: final_result,
        status,
        boards: Vec::new(),
    })
}

/// Parse an `art=2` team pairings sheet across all published rounds.
pub fn parse_pairings_sheet(rows: &[Vec<String>]) -> Result<PairingsTable, PlyResultsError> {
    let (header_pos, cols) = find_team_pairing_header(rows).ok_or_else(|| {
        PlyResultsError::shape_changed(
            "team pairings header not recognized (requires mirrored team and result columns)",
            "team_pairings_header_not_found",
        )
    })?;

    let mut current = rows[..header_pos]
        .iter()
        .rev()
        .find_map(|row| parse_round_heading_details(row))
        .map(|(round, label, date, time)| PairingRound {
            round: Some(round),
            label: Some(label),
            date,
            time,
            rows: Vec::new(),
        });

    let mut rounds = Vec::new();
    for row in rows.iter().skip(header_pos + 1) {
        if is_footer_row(row) {
            break;
        }
        if let Some((round, label, date, time)) = parse_round_heading_details(row) {
            if let Some(prev) = current.take()
                && !prev.rows.is_empty()
            {
                rounds.push(prev);
            }
            current = Some(PairingRound {
                round: Some(round),
                label: Some(label),
                date,
                time,
                rows: Vec::new(),
            });
            continue;
        }
        if let Some(pairing) = parse_team_pairing_row(row, &cols) {
            match current.as_mut() {
                Some(round) => round.rows.push(pairing),
                None => {
                    current = Some(PairingRound {
                        round: None,
                        label: None,
                        date: None,
                        time: None,
                        rows: vec![pairing],
                    });
                }
            }
        }
    }
    if let Some(last) = current.take()
        && !last.rows.is_empty()
    {
        rounds.push(last);
    }
    if rounds.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "team pairings table header found but contains no match rows",
            "empty_team_pairings_rows",
        ));
    }

    Ok(PairingsTable {
        schema_version: SCHEMA_VERSION,
        title: sheet_title(rows, header_pos),
        metadata: extract_sheet_metadata(rows, header_pos),
        rounds,
        warnings: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Team board-by-board pairings (`art=3`)
// ---------------------------------------------------------------------------

fn is_board_marker_header(cell: &str) -> bool {
    matches!(
        header_key(cell).as_str(),
        "bo" | "br" | "board" | "brett" | "tisch" | "mesa" | "ech" | "доска" | "לוח"
    )
}

/// Parse an `art=3` board-by-board team pairings sheet.
pub fn parse_board_pairings_sheet(rows: &[Vec<String>]) -> Result<PairingsTable, PlyResultsError> {
    #[derive(Clone, Copy)]
    struct BoardMatchLayout {
        home_title_col: usize,
        home_name_col: usize,
        home_rtg_col: usize,
        away_title_col: usize,
        away_name_col: usize,
        away_rtg_col: usize,
        result_col: usize,
    }
    let default_layout = BoardMatchLayout {
        home_title_col: 1,
        home_name_col: 2,
        home_rtg_col: 3,
        away_title_col: 5,
        away_name_col: 6,
        away_rtg_col: 7,
        result_col: 8,
    };

    let mut rounds = Vec::new();
    let mut current_round: Option<PairingRound> = None;
    let mut current_match: Option<TeamPairingRow> = None;
    let mut current_layout = default_layout;
    let mut first_round_pos: Option<usize> = None;

    for (row_idx, row) in rows.iter().enumerate() {
        if is_footer_row(row) {
            break;
        }
        if let Some((round, label, date, time)) = parse_round_heading_details(row) {
            if first_round_pos.is_none() {
                first_round_pos = Some(row_idx);
            }
            if let Some(match_row) = current_match.take()
                && let Some(r) = current_round.as_mut()
            {
                r.rows.push(match_row);
            }
            if let Some(prev_round) = current_round.take()
                && !prev_round.rows.is_empty()
            {
                rounds.push(prev_round);
            }
            current_round = Some(PairingRound {
                round: Some(round),
                label: Some(label),
                date,
                time,
                rows: Vec::new(),
            });
            continue;
        }

        if current_round.is_none() || row.is_empty() {
            continue;
        }

        let first = cell_at(row, 0);
        if is_board_marker_header(&first) {
            if let Some(match_row) = current_match.take()
                && let Some(r) = current_round.as_mut()
            {
                r.rows.push(match_row);
            }
            let dash_idx = row
                .iter()
                .enumerate()
                .skip(3)
                .find_map(|(i, c)| (c.trim() == "-").then_some(i))
                .unwrap_or(4);
            let away_title_col = dash_idx + 1;
            let away_name_col = dash_idx + 2;
            let away_rtg_col = dash_idx + 3;
            let result_col = row
                .iter()
                .enumerate()
                .skip(away_rtg_col + 1)
                .rev()
                .find_map(|(i, c)| (!c.trim().is_empty()).then_some(i))
                .unwrap_or(away_rtg_col + 1);
            current_layout = BoardMatchLayout {
                home_title_col: 1,
                home_name_col: 2,
                home_rtg_col: 3,
                away_title_col,
                away_name_col,
                away_rtg_col,
                result_col,
            };

            let board = cell_at(row, current_layout.home_title_col);
            let white_raw = cell_at(row, current_layout.home_name_col);
            let black_raw = cell_at(row, current_layout.away_name_col);
            let (white_team, white_fed) = split_team_name_and_federation(&white_raw);
            let (black_team, black_fed) = split_team_name_and_federation(&black_raw);
            let result = cell_opt(row, current_layout.result_col);
            let status =
                classify_pairing_status(non_empty_opt(&black_team).as_deref(), result.as_deref());
            let final_result = if status == PairingStatus::Unplayed {
                None
            } else {
                result
            };

            current_match = Some(TeamPairingRow {
                board,
                white_team,
                white_team_raw: white_raw,
                white_federation: white_fed,
                white_start_no: cell_opt(row, current_layout.home_title_col),
                black_team,
                black_team_raw: black_raw,
                black_federation: black_fed,
                black_start_no: cell_opt(row, current_layout.away_title_col),
                white_mp: None,
                black_mp: None,
                white_pts: None,
                black_pts: None,
                result: final_result,
                status,
                boards: Vec::new(),
            });
            continue;
        }

        if first.contains('/')
            && let Some(match_row) = current_match.as_mut()
        {
            let parts: Vec<&str> = first.split('/').collect();
            let board_no = if parts.len() > 1 {
                parts[1].trim().to_string()
            } else {
                first.clone()
            };
            let home_title = cell_opt(row, current_layout.home_title_col);
            let (home_name, home_color) =
                clean_player_name_and_color(&cell_at(row, current_layout.home_name_col));
            let home_rating = cell_opt(row, current_layout.home_rtg_col);
            let away_title = cell_opt(row, current_layout.away_title_col);
            let (away_name, away_color) =
                clean_player_name_and_color(&cell_at(row, current_layout.away_name_col));
            let away_rating = cell_opt(row, current_layout.away_rtg_col);
            let raw_result = cell_opt(row, current_layout.result_col);

            let home_is_bye = home_name.is_empty() || is_nonparticipant_label(&home_name);
            let away_is_bye = away_name.is_empty() || is_nonparticipant_label(&away_name);
            let status = if home_is_bye {
                classify_pairing_status(Some(&home_name), raw_result.as_deref())
            } else {
                classify_pairing_status(Some(&away_name), raw_result.as_deref())
            };
            let result = if status == PairingStatus::Unplayed {
                None
            } else {
                raw_result
            };

            let (white_name, black_name) = match (home_color, away_color) {
                (BoardColor::Black, _) | (_, BoardColor::White) => (
                    (!away_is_bye).then_some(away_name.clone()),
                    (!home_is_bye).then_some(home_name.clone()),
                ),
                _ => (
                    (!home_is_bye).then_some(home_name.clone()),
                    (!away_is_bye).then_some(away_name.clone()),
                ),
            };

            match_row.boards.push(BoardPairingRow {
                board: board_no,
                home_title,
                home_name,
                home_rating,
                home_color,
                away_title,
                away_name,
                away_rating,
                away_color,
                white_name,
                black_name,
                result,
                status,
            });
        }
    }

    if let Some(match_row) = current_match.take()
        && let Some(r) = current_round.as_mut()
    {
        r.rows.push(match_row);
    }
    if let Some(prev_round) = current_round.take()
        && !prev_round.rows.is_empty()
    {
        rounds.push(prev_round);
    }

    if rounds.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "board pairings table has no recognized round/match rows",
            "empty_board_pairings_rows",
        ));
    }

    let meta_end = first_round_pos.unwrap_or(rows.len().min(10));
    let title = sheet_title(rows, meta_end).or_else(|| Some("Board Pairings".to_string()));

    Ok(PairingsTable {
        schema_version: SCHEMA_VERSION,
        title,
        metadata: extract_sheet_metadata(rows, meta_end),
        rounds,
        warnings: Vec::new(),
    })
}

/// Merge individual board pairings (`art=3`) into team pairings (`art=2`) by validated
/// round identity and decoration-stripped team names.
///
/// Never matches by the `board` field (whose meaning differs between `art=2` and `art=3`)
/// and refuses ambiguous matches rather than guessing.
pub fn merge_pairings_with_boards(
    pairings: &mut PairingsTable,
    boards_table: &PairingsTable,
) -> MergeReport {
    let mut report = MergeReport::default();

    for round in &mut pairings.rounds {
        let round_key = round
            .round
            .clone()
            .or_else(|| round.label.clone())
            .unwrap_or_default();

        let matched_board_round = boards_table.rounds.iter().find(|br| {
            (round.round.is_some() && br.round == round.round)
                || (round.label.is_some() && br.label == round.label)
        });

        let Some(boards_round) = matched_board_round else {
            report.unmatched_rounds.push(round_key);
            continue;
        };

        let mut used_board_indices = HashSet::new();

        for match_row in &mut round.rows {
            if matches!(
                match_row.status,
                PairingStatus::Bye | PairingStatus::Unpaired | PairingStatus::Unknown
            ) {
                continue;
            }
            let white = clean_team_name(&match_row.white_team);
            let black = clean_team_name(&match_row.black_team);

            let candidates: Vec<(usize, &TeamPairingRow)> = boards_round
                .rows
                .iter()
                .enumerate()
                .filter(|(_, bm)| {
                    clean_team_name(&bm.white_team).eq_ignore_ascii_case(&white)
                        && clean_team_name(&bm.black_team).eq_ignore_ascii_case(&black)
                })
                .collect();

            match candidates.len() {
                0 => {
                    report
                        .unmatched_team_matches
                        .push(UnmatchedMatchDiagnostic {
                            round: round_key.clone(),
                            white_team: white,
                            black_team: black,
                        });
                }
                1 => {
                    let (idx, bm) = candidates[0];
                    used_board_indices.insert(idx);
                    match_row.boards = bm.boards.clone();
                    report.matched_matches += 1;
                }
                count => {
                    report.ambiguous_matches.push(AmbiguousMatchDiagnostic {
                        round: round_key.clone(),
                        white_team: white,
                        black_team: black,
                        candidate_count: count,
                    });
                }
            }
        }

        for (idx, bm) in boards_round.rows.iter().enumerate() {
            if !used_board_indices.contains(&idx) {
                report
                    .unmatched_board_matches
                    .push(UnmatchedMatchDiagnostic {
                        round: round_key.clone(),
                        white_team: clean_team_name(&bm.white_team),
                        black_team: clean_team_name(&bm.black_team),
                    });
            }
        }
    }

    if !report.ambiguous_matches.is_empty() {
        pairings.warnings.push(ParseWarning {
            code: "ambiguous_board_merge".to_string(),
            message: format!(
                "{} team match(es) had multiple board-pairing candidates and were not guessed",
                report.ambiguous_matches.len()
            ),
        });
    }

    report
}

// ---------------------------------------------------------------------------
// Individual pairings (`art=2` individual events)
// ---------------------------------------------------------------------------

struct IndividualPairingColumns {
    board_idx: usize,
    white_name_idx: usize,
    black_name_idx: usize,
    white_sno_idx: Option<usize>,
    black_sno_idx: Option<usize>,
    white_title_idx: Option<usize>,
    black_title_idx: Option<usize>,
    white_fed_idx: Option<usize>,
    black_fed_idx: Option<usize>,
    white_rtg_idx: Option<usize>,
    black_rtg_idx: Option<usize>,
    white_pts_idx: Option<usize>,
    black_pts_idx: Option<usize>,
    white_res_idx: Option<usize>,
    black_res_idx: Option<usize>,
    single_res_idx: Option<usize>,
}

fn detect_individual_pairing_columns(row: &[String]) -> Option<IndividualPairingColumns> {
    let keys: Vec<String> = row.iter().map(|cell| header_key(cell)).collect();
    let white_explicit = keys.iter().position(|k| {
        matches!(
            k.as_str(),
            "white" | "weiß" | "weiss" | "blancs" | "blancas" | "белые"
        )
    });
    let black_explicit = keys.iter().position(|k| {
        matches!(
            k.as_str(),
            "black" | "schwarz" | "noirs" | "negras" | "черные"
        )
    });

    let (white_name_idx, black_name_idx) = match (white_explicit, black_explicit) {
        (Some(w), Some(b)) if b > w + 1 => (w, b),
        _ => {
            let name_cols: Vec<usize> = keys
                .iter()
                .enumerate()
                .filter_map(|(i, k)| is_player_name_header(k).then_some(i))
                .collect();
            if name_cols.len() != 2 || name_cols[1] <= name_cols[0] + 1 {
                return None;
            }
            (name_cols[0], name_cols[1])
        }
    };

    let res_cols: Vec<usize> = keys
        .iter()
        .enumerate()
        .filter_map(|(i, k)| is_result_header(k).then_some(i))
        .collect();
    if res_cols.is_empty() {
        return None;
    }

    let mid = (white_name_idx + black_name_idx) / 2;
    let (white_res_idx, black_res_idx, single_res_idx) = if res_cols.len() >= 2 {
        (Some(res_cols[0]), Some(*res_cols.last().unwrap()), None)
    } else {
        (None, None, Some(res_cols[0]))
    };

    let board_idx = keys
        .iter()
        .position(|k| matches!(k.as_str(), "bo" | "no" | "br" | "board" | "tisch" | "№"))
        .unwrap_or(0);

    let find_left = |pred: &dyn Fn(&str) -> bool| -> Option<usize> {
        keys[..=mid.min(keys.len().saturating_sub(1))]
            .iter()
            .enumerate()
            .find_map(|(i, k)| (i != board_idx && pred(k)).then_some(i))
    };
    let find_right = |pred: &dyn Fn(&str) -> bool| -> Option<usize> {
        keys.iter()
            .enumerate()
            .skip(mid + 1)
            .find_map(|(i, k)| pred(k).then_some(i))
    };

    let is_sno = |k: &str| matches!(classify_header(k), Role::StartNo);
    let is_title = |k: &str| matches!(classify_header(k), Role::Title);
    let is_fed = |k: &str| matches!(classify_header(k), Role::Federation);
    let is_rtg = |k: &str| matches!(classify_header(k), Role::Rating);
    let is_pts = |k: &str| matches!(classify_header(k), Role::GamePoints);

    let white_title_idx = find_left(&is_title).or_else(|| {
        (white_name_idx > 0 && keys[white_name_idx - 1].is_empty()).then_some(white_name_idx - 1)
    });
    let black_title_idx = find_right(&is_title).or_else(|| {
        (black_name_idx > 0 && keys[black_name_idx - 1].is_empty()).then_some(black_name_idx - 1)
    });

    Some(IndividualPairingColumns {
        board_idx,
        white_name_idx,
        black_name_idx,
        white_sno_idx: find_left(&is_sno),
        black_sno_idx: find_right(&is_sno),
        white_title_idx,
        black_title_idx,
        white_fed_idx: find_left(&is_fed),
        black_fed_idx: find_right(&is_fed),
        white_rtg_idx: find_left(&is_rtg),
        black_rtg_idx: find_right(&is_rtg),
        white_pts_idx: find_left(&is_pts),
        black_pts_idx: find_right(&is_pts),
        white_res_idx,
        black_res_idx,
        single_res_idx,
    })
}

/// Parse an individual-event pairings sheet (`art=2`).
pub fn parse_individual_pairings_sheet(
    rows: &[Vec<String>],
) -> Result<IndividualPairingsTable, PlyResultsError> {
    let (header_pos, cols) = rows
        .iter()
        .enumerate()
        .find_map(|(i, r)| detect_individual_pairing_columns(r).map(|c| (i, c)))
        .ok_or_else(|| {
            PlyResultsError::shape_changed(
                "individual pairings header not recognized (requires mirrored player/white-black and result columns)",
                "individual_pairings_header_not_found",
            )
        })?;

    let mut current = rows[..header_pos]
        .iter()
        .rev()
        .find_map(|row| parse_round_heading_details(row))
        .map(|(round, label, date, time)| IndividualPairingRound {
            round: Some(round),
            label: Some(label),
            date,
            time,
            rows: Vec::new(),
        });

    let mut rounds = Vec::new();
    for row in rows.iter().skip(header_pos + 1) {
        if is_footer_row(row) {
            break;
        }
        if let Some((round, label, date, time)) = parse_round_heading_details(row) {
            if let Some(prev) = current.take()
                && !prev.rows.is_empty()
            {
                rounds.push(prev);
            }
            current = Some(IndividualPairingRound {
                round: Some(round),
                label: Some(label),
                date,
                time,
                rows: Vec::new(),
            });
            continue;
        }

        let board = cell_at(row, cols.board_idx);
        if board.parse::<u32>().is_err() {
            continue;
        }
        let Some(white_name) = cell_opt(row, cols.white_name_idx) else {
            continue;
        };
        let black_raw = cell_opt(row, cols.black_name_idx);
        let status_opponent = black_raw.as_deref();
        let black_raw_label = black_raw.as_ref().filter(|b| is_unpaired_label(b)).cloned();

        let raw_result = match (cols.white_res_idx, cols.black_res_idx, cols.single_res_idx) {
            (Some(wr), Some(br), _) => match (cell_opt(row, wr), cell_opt(row, br)) {
                (Some(w), Some(b)) => Some(format!("{w} - {b}")),
                _ => None,
            },
            (_, _, Some(sr)) => cell_opt(row, sr),
            _ => None,
        };
        let status = classify_pairing_status(status_opponent, raw_result.as_deref());
        let result = if status == PairingStatus::Unplayed {
            None
        } else {
            raw_result
        };

        let pairing = IndividualPairingRow {
            board,
            white_start_no: cols.white_sno_idx.and_then(|i| cell_opt(row, i)),
            white_title: cols
                .white_title_idx
                .and_then(|i| skill_title(&cell_at(row, i))),
            white_name,
            white_federation: cols.white_fed_idx.and_then(|i| cell_opt(row, i)),
            white_rating: cols.white_rtg_idx.and_then(|i| cell_opt(row, i)),
            white_pts: cols.white_pts_idx.and_then(|i| cell_opt(row, i)),
            black_start_no: cols.black_sno_idx.and_then(|i| cell_opt(row, i)),
            black_title: cols
                .black_title_idx
                .and_then(|i| skill_title(&cell_at(row, i))),
            black_name: black_raw.filter(|b| !is_nonparticipant_label(b)),
            black_raw_label,
            black_federation: cols.black_fed_idx.and_then(|i| cell_opt(row, i)),
            black_rating: cols.black_rtg_idx.and_then(|i| cell_opt(row, i)),
            black_pts: cols.black_pts_idx.and_then(|i| cell_opt(row, i)),
            result,
            status,
        };

        match current.as_mut() {
            Some(round) => round.rows.push(pairing),
            None => {
                current = Some(IndividualPairingRound {
                    round: None,
                    label: None,
                    date: None,
                    time: None,
                    rows: vec![pairing],
                });
            }
        }
    }

    if let Some(last) = current.take()
        && !last.rows.is_empty()
    {
        rounds.push(last);
    }
    if rounds.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "individual pairings header found but contains no pairing rows",
            "empty_individual_pairings_rows",
        ));
    }

    Ok(IndividualPairingsTable {
        schema_version: SCHEMA_VERSION,
        title: sheet_title(rows, header_pos),
        metadata: extract_sheet_metadata(rows, header_pos),
        rounds,
        warnings: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Round schedule (`art=14`) and derivation from pairings
// ---------------------------------------------------------------------------

fn find_schedule_header(
    rows: &[Vec<String>],
) -> Option<(usize, usize, Option<usize>, Option<usize>)> {
    for (idx, row) in rows.iter().enumerate() {
        let keys: Vec<String> = row.iter().map(|c| header_key(c)).collect();
        let round_col = keys.iter().position(|k| {
            matches!(
                k.as_str(),
                "rd" | "round" | "runde" | "ronda" | "ronde" | "тур" | "סיבוב"
            )
        });
        let date_col = keys
            .iter()
            .position(|k| matches!(k.as_str(), "date" | "datum" | "fecha" | "дата" | "תאריך"));
        let time_col = keys.iter().position(|k| {
            matches!(
                k.as_str(),
                "time" | "zeit" | "uhrzeit" | "hora" | "heure" | "время" | "שעה"
            )
        });
        if let Some(rc) = round_col
            && (date_col.is_some() || time_col.is_some())
        {
            return Some((idx, rc, date_col, time_col));
        }
    }
    None
}

/// Parse a published round schedule sheet (`art=14`).
pub fn parse_round_schedule_sheet(
    rows: &[Vec<String>],
) -> Result<RoundScheduleTable, PlyResultsError> {
    let (header_pos, round_col, date_col, time_col) =
        find_schedule_header(rows).ok_or_else(|| {
            PlyResultsError::shape_changed(
                "round schedule header not recognized (requires round plus date/time column)",
                "schedule_header_not_found",
            )
        })?;

    let mut entries = Vec::new();
    for row in rows.iter().skip(header_pos + 1) {
        if is_footer_row(row) {
            break;
        }
        let Some(round) = cell_opt(row, round_col) else {
            continue;
        };
        let date = date_col.and_then(|i| cell_opt(row, i));
        let time = time_col.and_then(|i| cell_opt(row, i));
        if date.is_none() && time.is_none() {
            continue;
        }
        entries.push(RoundScheduleEntry {
            round: Some(round),
            label: None,
            date,
            time,
        });
    }

    if entries.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "round schedule header found but contains no schedule entries",
            "empty_schedule_rows",
        ));
    }

    Ok(RoundScheduleTable {
        schema_version: SCHEMA_VERSION,
        title: sheet_title(rows, header_pos),
        metadata: extract_sheet_metadata(rows, header_pos),
        entries,
        warnings: Vec::new(),
    })
}

/// Derive a round schedule strictly from published round headings in a team pairings table.
#[must_use]
pub fn derive_round_schedule_from_pairings(table: &PairingsTable) -> RoundScheduleTable {
    let entries = table
        .rounds
        .iter()
        .map(|r| RoundScheduleEntry {
            round: r.round.clone(),
            label: r.label.clone(),
            date: r.date.clone(),
            time: r.time.clone(),
        })
        .collect();
    RoundScheduleTable {
        schema_version: SCHEMA_VERSION,
        title: table.title.clone(),
        metadata: table.metadata.clone(),
        entries,
        warnings: Vec::new(),
    }
}

// ---------------------------------------------------------------------------
// Player history / player card (`art=9`)
// ---------------------------------------------------------------------------

fn find_player_history_header(rows: &[Vec<String>]) -> Option<usize> {
    rows.iter().position(|row| {
        let keys: Vec<String> = row.iter().map(|c| header_key(c)).collect();
        let has_round = keys.iter().any(|k| {
            matches!(
                k.as_str(),
                "rd" | "round" | "runde" | "ronda" | "ronde" | "тур"
            )
        });
        let has_name = keys.iter().filter(|k| is_player_name_header(k)).count() == 1;
        let has_res = keys.iter().any(|k| is_result_header(k));
        has_round && has_name && has_res
    })
}

/// Parse a published player history / player info sheet (`art=9`).
pub fn parse_player_history_sheet(
    rows: &[Vec<String>],
) -> Result<PlayerHistoryTable, PlyResultsError> {
    let header_pos = find_player_history_header(rows).ok_or_else(|| {
        PlyResultsError::shape_changed(
            "player history header not recognized (requires round, opponent name, and result columns)",
            "player_history_header_not_found",
        )
    })?;
    let header = &rows[header_pos];
    let keys: Vec<String> = header.iter().map(|c| header_key(c)).collect();

    let round_idx = keys
        .iter()
        .position(|k| {
            matches!(
                k.as_str(),
                "rd" | "round" | "runde" | "ronda" | "ronde" | "тур"
            )
        })
        .unwrap();
    let name_idx = keys.iter().position(|k| is_player_name_header(k)).unwrap();
    let res_idx = keys.iter().position(|k| is_result_header(k)).unwrap();
    let board_idx = keys
        .iter()
        .position(|k| matches!(k.as_str(), "bo" | "br" | "board" | "tisch"));
    let sno_idx = keys
        .iter()
        .position(|k| matches!(classify_header(k), Role::StartNo));
    let rtg_idx = keys
        .iter()
        .position(|k| matches!(classify_header(k), Role::Rating));
    let fed_idx = keys
        .iter()
        .position(|k| matches!(classify_header(k), Role::Federation));
    let pts_idx = keys
        .iter()
        .position(|k| matches!(classify_header(k), Role::GamePoints));
    let color_idx = keys.iter().position(|k| {
        matches!(
            k.as_str(),
            "color" | "colour" | "farbe" | "цвет" | "צבע" | "col"
        )
    });
    let title_idx = keys
        .iter()
        .position(|k| matches!(classify_header(k), Role::Title))
        .or_else(|| (name_idx > 0 && keys[name_idx - 1].is_empty()).then_some(name_idx - 1));

    let mut out_rows = Vec::new();
    for row in rows.iter().skip(header_pos + 1) {
        if is_footer_row(row) {
            break;
        }
        let Some(round) = cell_opt(row, round_idx) else {
            continue;
        };
        if round.parse::<u32>().is_err() {
            continue;
        }
        let raw_name = cell_opt(row, name_idx);
        let opponent_raw_label = raw_name.as_ref().filter(|n| is_unpaired_label(n)).cloned();
        let raw_result_full = cell_opt(row, res_idx);
        let mut color = color_idx
            .and_then(|i| cell_opt(row, i))
            .map(|c| match c.to_lowercase().as_str() {
                "w" | "white" | "weiß" | "weiss" | "б" => BoardColor::White,
                "b" | "s" | "black" | "schwarz" | "ч" => BoardColor::Black,
                _ => BoardColor::Unknown,
            })
            .unwrap_or(BoardColor::Unknown);
        let raw_result = raw_result_full.map(|r| {
            let trimmed = r.trim();
            if color == BoardColor::Unknown {
                if let Some(rest) = trimmed
                    .strip_prefix("w ")
                    .or_else(|| trimmed.strip_prefix("W "))
                {
                    color = BoardColor::White;
                    return rest.trim().to_string();
                }
                if let Some(rest) = trimmed
                    .strip_prefix("b ")
                    .or_else(|| trimmed.strip_prefix("B "))
                    .or_else(|| trimmed.strip_prefix("s "))
                    .or_else(|| trimmed.strip_prefix("S "))
                {
                    color = BoardColor::Black;
                    return rest.trim().to_string();
                }
            }
            trimmed.to_string()
        });
        let status = classify_pairing_status(raw_name.as_deref(), raw_result.as_deref());
        let result = if status == PairingStatus::Unplayed {
            None
        } else {
            raw_result
        };

        out_rows.push(PlayerHistoryRow {
            round,
            board: board_idx.and_then(|i| cell_opt(row, i)),
            opponent_start_no: sno_idx.and_then(|i| cell_opt(row, i)),
            opponent_title: title_idx.and_then(|i| skill_title(&cell_at(row, i))),
            opponent_name: raw_name.filter(|n| !is_nonparticipant_label(n)),
            opponent_raw_label,
            opponent_rating: rtg_idx.and_then(|i| cell_opt(row, i)),
            opponent_federation: fed_idx.and_then(|i| cell_opt(row, i)),
            opponent_pts: pts_idx.and_then(|i| cell_opt(row, i)),
            color,
            result,
            status,
        });
    }

    if out_rows.is_empty() {
        return Err(PlyResultsError::shape_changed(
            "player history header found but contains no round rows",
            "empty_player_history_rows",
        ));
    }

    let metadata = extract_sheet_metadata(rows, header_pos);
    let player_name = metadata
        .extra
        .iter()
        .find(|e| e.label.eq_ignore_ascii_case("name") || e.label.eq_ignore_ascii_case("player"))
        .map(|e| e.value.clone())
        .or_else(|| {
            rows[..header_pos].iter().find_map(|r| {
                let filled: Vec<&str> = r
                    .iter()
                    .map(|c| c.trim())
                    .filter(|c| !c.is_empty())
                    .collect();
                if filled.len() == 2 && is_player_name_header(&header_key(filled[0])) {
                    Some(filled[1].to_string())
                } else {
                    None
                }
            })
        });

    Ok(PlayerHistoryTable {
        schema_version: SCHEMA_VERSION,
        player_name,
        title: sheet_title(rows, header_pos),
        metadata,
        rows: out_rows,
        warnings: Vec::new(),
    })
}

// ---------------------------------------------------------------------------
// Derived competitor schedules from published pairings (no fabrication)
// ---------------------------------------------------------------------------

/// Derive a team's schedule strictly from published team pairings rounds.
#[must_use]
pub fn derive_team_schedule(table: &PairingsTable, team_name: &str) -> CompetitorSchedule {
    let target = clean_team_name(team_name);
    let mut entries = Vec::new();
    if target.is_empty() {
        return CompetitorSchedule {
            schema_version: SCHEMA_VERSION,
            kind: EventKind::Team,
            name: target,
            entries,
        };
    }

    for (round_index, round) in table.rounds.iter().enumerate() {
        for row in &round.rows {
            let white = clean_team_name(&row.white_team);
            let black = clean_team_name(&row.black_team);
            if white.eq_ignore_ascii_case(&target) {
                entries.push(ScheduleEntry {
                    round_index,
                    round: round.round.clone(),
                    round_label: round.label.clone(),
                    date: round.date.clone(),
                    time: round.time.clone(),
                    board: row.board.clone(),
                    color: BoardColor::White,
                    opponent: (!is_nonparticipant_label(&black)).then_some(black),
                    opponent_team: None,
                    team: Some(white),
                    result: row.result.clone(),
                    status: row.status,
                });
            } else if black.eq_ignore_ascii_case(&target) {
                entries.push(ScheduleEntry {
                    round_index,
                    round: round.round.clone(),
                    round_label: round.label.clone(),
                    date: round.date.clone(),
                    time: round.time.clone(),
                    board: row.board.clone(),
                    color: BoardColor::Black,
                    opponent: Some(white),
                    opponent_team: None,
                    team: Some(black),
                    result: row.result.clone(),
                    status: row.status,
                });
            }
        }
    }

    CompetitorSchedule {
        schema_version: SCHEMA_VERSION,
        kind: EventKind::Team,
        name: target,
        entries,
    }
}

/// Derive a player's schedule strictly from published board pairings inside a team event.
#[must_use]
pub fn derive_player_schedule_from_team_pairings(
    table: &PairingsTable,
    player_name: &str,
) -> CompetitorSchedule {
    let target = player_name.trim().to_string();
    let mut entries = Vec::new();
    if target.is_empty() {
        return CompetitorSchedule {
            schema_version: SCHEMA_VERSION,
            kind: EventKind::Player,
            name: target,
            entries,
        };
    }

    for (round_index, round) in table.rounds.iter().enumerate() {
        for match_row in &round.rows {
            for b in &match_row.boards {
                if b.home_name.trim().eq_ignore_ascii_case(&target) {
                    entries.push(ScheduleEntry {
                        round_index,
                        round: round.round.clone(),
                        round_label: round.label.clone(),
                        date: round.date.clone(),
                        time: round.time.clone(),
                        board: b.board.clone(),
                        color: b.home_color,
                        opponent: (!b.away_name.is_empty()
                            && !is_nonparticipant_label(&b.away_name))
                        .then(|| b.away_name.clone()),
                        opponent_team: Some(match_row.black_team.clone()),
                        team: Some(match_row.white_team.clone()),
                        result: b.result.clone(),
                        status: b.status,
                    });
                } else if b.away_name.trim().eq_ignore_ascii_case(&target) {
                    entries.push(ScheduleEntry {
                        round_index,
                        round: round.round.clone(),
                        round_label: round.label.clone(),
                        date: round.date.clone(),
                        time: round.time.clone(),
                        board: b.board.clone(),
                        color: b.away_color,
                        opponent: (!b.home_name.is_empty()
                            && !is_nonparticipant_label(&b.home_name))
                        .then(|| b.home_name.clone()),
                        opponent_team: Some(match_row.white_team.clone()),
                        team: Some(match_row.black_team.clone()),
                        result: b.result.clone(),
                        status: b.status,
                    });
                }
            }
        }
    }

    CompetitorSchedule {
        schema_version: SCHEMA_VERSION,
        kind: EventKind::Player,
        name: target,
        entries,
    }
}

/// Derive a player's schedule strictly from published individual pairings rounds.
#[must_use]
pub fn derive_player_schedule_from_individual_pairings(
    table: &IndividualPairingsTable,
    player_name: &str,
) -> CompetitorSchedule {
    let target = player_name.trim().to_string();
    let mut entries = Vec::new();
    if target.is_empty() {
        return CompetitorSchedule {
            schema_version: SCHEMA_VERSION,
            kind: EventKind::Player,
            name: target,
            entries,
        };
    }

    for (round_index, round) in table.rounds.iter().enumerate() {
        for row in &round.rows {
            if row.white_name.trim().eq_ignore_ascii_case(&target) {
                entries.push(ScheduleEntry {
                    round_index,
                    round: round.round.clone(),
                    round_label: round.label.clone(),
                    date: round.date.clone(),
                    time: round.time.clone(),
                    board: row.board.clone(),
                    color: BoardColor::White,
                    opponent: row.black_name.clone(),
                    opponent_team: None,
                    team: None,
                    result: row.result.clone(),
                    status: row.status,
                });
            } else if row
                .black_name
                .as_deref()
                .is_some_and(|b| b.trim().eq_ignore_ascii_case(&target))
            {
                entries.push(ScheduleEntry {
                    round_index,
                    round: round.round.clone(),
                    round_label: round.label.clone(),
                    date: round.date.clone(),
                    time: round.time.clone(),
                    board: row.board.clone(),
                    color: BoardColor::Black,
                    opponent: Some(row.white_name.clone()),
                    opponent_team: None,
                    team: None,
                    result: row.result.clone(),
                    status: row.status,
                });
            }
        }
    }

    CompetitorSchedule {
        schema_version: SCHEMA_VERSION,
        kind: EventKind::Player,
        name: target,
        entries,
    }
}

// ---------------------------------------------------------------------------
// Explicit dispatch and safe auto-detection
// ---------------------------------------------------------------------------

/// Parse a decoded sheet grid using an explicit [`TableKind`].
pub fn parse_sheet_as(
    rows: &[Vec<String>],
    kind: TableKind,
) -> Result<ParsedSheet, PlyResultsError> {
    match kind {
        TableKind::Standings => parse_standings_sheet(rows).map(ParsedSheet::Standings),
        TableKind::StartingList => parse_starting_list_sheet(rows).map(ParsedSheet::StartingList),
        TableKind::TeamPairings => parse_pairings_sheet(rows).map(ParsedSheet::TeamPairings),
        TableKind::BoardPairings => {
            parse_board_pairings_sheet(rows).map(ParsedSheet::BoardPairings)
        }
        TableKind::IndividualPairings => {
            parse_individual_pairings_sheet(rows).map(ParsedSheet::IndividualPairings)
        }
        TableKind::RoundSchedule => {
            parse_round_schedule_sheet(rows).map(ParsedSheet::RoundSchedule)
        }
        TableKind::PlayerHistory => {
            parse_player_history_sheet(rows).map(ParsedSheet::PlayerHistory)
        }
    }
}

/// Automatically classify and parse a decoded worksheet grid when its shape is unambiguous.
///
/// Rejects unrecognized or genuinely ambiguous sheets with [`crate::ErrorCode::ShapeChanged`].
pub fn parse_sheet_auto(rows: &[Vec<String>]) -> Result<ParsedSheet, PlyResultsError> {
    parse_sheet_auto_cow(Cow::Borrowed(rows))
}

pub(crate) fn parse_sheet_auto_owned(
    rows: Vec<Vec<String>>,
) -> Result<ParsedSheet, PlyResultsError> {
    parse_sheet_auto_cow(Cow::Owned(rows))
}

fn parse_sheet_auto_cow(rows: Cow<'_, [Vec<String>]>) -> Result<ParsedSheet, PlyResultsError> {
    if find_team_pairing_header(&rows).is_some() {
        return parse_pairings_sheet(&rows).map(ParsedSheet::TeamPairings);
    }
    if rows
        .iter()
        .any(|r| detect_individual_pairing_columns(r).is_some())
    {
        return parse_individual_pairings_sheet(&rows).map(ParsedSheet::IndividualPairings);
    }
    if rows
        .iter()
        .any(|r| parse_round_heading_details(r).is_some())
        && rows
            .iter()
            .any(|r| !r.is_empty() && is_board_marker_header(&r[0]))
    {
        return parse_board_pairings_sheet(&rows).map(ParsedSheet::BoardPairings);
    }
    if let Some(header) = find_standings_header(&rows) {
        return parse_standings_cow(rows, Some(header)).map(ParsedSheet::Standings);
    }
    if find_player_history_header(&rows).is_some() {
        return parse_player_history_sheet(&rows).map(ParsedSheet::PlayerHistory);
    }
    if find_starting_list_header(&rows).is_some() {
        return parse_starting_list_sheet(&rows).map(ParsedSheet::StartingList);
    }
    if find_schedule_header(&rows).is_some() {
        return parse_round_schedule_sheet(&rows).map(ParsedSheet::RoundSchedule);
    }
    Err(PlyResultsError::shape_changed(
        "worksheet does not match any supported chess-results table shape",
        "unrecognized_sheet_shape",
    ))
}

#[cfg(test)]
mod owned_standings_tests {
    use super::*;
    fn grid(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect()
    }
    #[test]
    fn owned_cells_preserve_duplicate_columns_and_bilingual_fallback() {
        for rows in [
            grid(&[
                &["Synthetic"],
                &[
                    "Rk.",
                    "SNo",
                    "Team",
                    "Mannschaft",
                    "FED",
                    "Rtg",
                    "FideID",
                    "Club",
                    "Pts",
                    "TB1",
                ],
                &[
                    "1", "1", "", " Team A ", "GER", "2000", "123", "Club A", "1", "9",
                ],
                &[
                    "",
                    "2",
                    "Team B",
                    " Mannschaft B ",
                    "ISR",
                    "0",
                    "",
                    "",
                    "0",
                    "0",
                ],
                &["Annotation"],
            ]),
            grid(&[
                &["Synthetic"],
                &[
                    "Rk.", "SNo", "", "Name", "Rtg", "RtgI", "FideID", "Club", "Pts", "TB1",
                ],
                &[
                    "1",
                    "1",
                    "GM",
                    " Player A ",
                    "2100",
                    "2050",
                    "123",
                    "City",
                    "1",
                    "9",
                ],
                &["1", "2", "", "Player B", "0", "0", "", "", "0", "0"],
            ]),
        ] {
            let borrowed = parse_standings_sheet(&rows).unwrap();
            let owned = parse_standings_sheet_owned(rows).unwrap();
            assert_eq!(owned, borrowed);
        }
    }
}
