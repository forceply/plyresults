//! Conservative provider-specific clock metadata normalization. No acquisition
//! is attempted; original provider labels remain in the legacy metadata.

use crate::tournament::{Fact, TournamentProvider};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

/// One declared clock period. A later stage allocates these seconds after the
/// previous declared move count; no implicit period or clock mode is inferred.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeControlStage {
    /// Seconds allocated at the start of this period.
    pub initial_seconds: u32,
    /// Per-move increment in seconds; absent means not specified by the input.
    pub increment_seconds: Option<u32>,
    /// Number of moves in this period, if explicitly supplied.
    pub moves: Option<u32>,
}

/// Normalized, ordered clock stages and a locale-neutral compact presentation.
/// Consumers can localize from the exact values instead of re-parsing raw text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeControl {
    /// Declared stages, in source order.
    pub stages: Vec<TimeControlStage>,
    /// Compact chess notation (whole minutes + increment seconds), explicit units for fractional minutes or unspecified increments.
    pub compact: String,
}

fn digits(s: &str) -> Option<u32> {
    (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}
fn positive(s: &str) -> Option<u32> {
    digits(s).filter(|n| *n > 0)
}
fn parse_provider_stage(s: &str) -> Option<TimeControlStage> {
    let (moves, duration) = match s.split_once('/') {
        Some((m, seconds)) => (Some(positive(m)?), seconds),
        None => (None, s),
    };
    let (initial_seconds, increment_seconds) = match duration.split_once('+') {
        Some((base, inc)) => (positive(base)?, Some(digits(inc)?)),
        // PGN seconds-only sudden death specifies no increment. A move-count
        // period omits any separate increment field; do not manufacture one.
        None => (positive(duration)?, moves.is_none().then_some(0)),
    };
    Some(TimeControlStage {
        initial_seconds,
        increment_seconds,
        moves,
    })
}
fn duration_with_unit(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    let end = trimmed
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(trimmed.len());
    let n = digits(&trimmed[..end])?;
    let unit = trimmed[end..].trim().trim_end_matches('.').to_lowercase();
    let factor = match unit.as_str() {
        "s" | "sec" | "secs" | "second" | "seconds" | "sek" | "sekunde" | "sekunden" | "seg"
        | "segundo" | "segundos" | "seconde" | "secondes" | "сек" | "секунда" | "секунды"
        | "секунд" | "שנייה" | "שניות" => 1,
        "m" | "min" | "mins" | "minute" | "minutes" | "minuten" | "minuto" | "minutos" | "мин"
        | "минута" | "минуты" | "минут" | "דקה" | "דקות" => 60,
        "h" | "hr" | "hrs" | "hour" | "hours" | "std" | "stunde" | "stunden" | "hora" | "horas"
        | "heure" | "heures" | "ч" | "час" | "часа" | "часов" | "שעה" | "שעות" => {
            3600
        }
        _ => return None,
    };
    n.checked_mul(factor)
}
fn parse_export_stage(s: &str) -> Option<TimeControlStage> {
    let (base, increment_seconds) = match s.split_once('+') {
        Some((base, inc)) => (base, Some(duration_with_unit(inc)?)),
        None => (s, None),
    };
    let initial_seconds = duration_with_unit(base).filter(|n| *n > 0)?;
    Some(TimeControlStage {
        initial_seconds,
        increment_seconds,
        moves: None,
    })
}
fn write_duration(out: &mut String, seconds: u32) {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    match (minutes, rest) {
        (0, _) => {
            let _ = write!(out, "{rest}s");
        }
        (_, 0) => {
            let _ = write!(out, "{minutes}m");
        }
        _ => {
            let _ = write!(out, "{minutes}m {rest}s");
        }
    }
}
fn compact(stages: &[TimeControlStage]) -> String {
    let mut text = String::new();
    for (i, s) in stages.iter().enumerate() {
        if i != 0 {
            text.push_str("; ");
        }
        if let Some(moves) = s.moves {
            let _ = write!(text, "{moves} moves / ");
        }
        // Standard chess shorthand is minutes+increment seconds when both
        // units are known. Preserve explicit zero rather than hiding it.
        if let Some(inc) = s.increment_seconds
            && s.initial_seconds.is_multiple_of(60)
        {
            let _ = write!(text, "{}+{inc}", s.initial_seconds / 60);
        } else {
            write_duration(&mut text, s.initial_seconds);
            if let Some(inc) = s.increment_seconds {
                let _ = write!(text, "+{inc}s");
            }
        }
    }
    text
}

/// Normalize only confidently recognized provider clock notation.
///
/// Chess.com PGN-style seconds, seconds+increment, and explicit move-count
/// stages are supported. Unknown provider variants, delay/hourglass modes,
/// ambiguous numbers or overflow are unknown, not coerced. Chess-results
/// requires explicit recognized duration units; an omitted increment remains
/// missing instead of inferring zero. The original raw label must be retained
/// by the caller, even when normalization succeeds. No text above 256 bytes
/// or more than eight ordered stages is interpreted.
pub fn normalize_time_control(
    raw: Option<&str>,
    provider: TournamentProvider,
) -> Fact<TimeControl> {
    let Some(raw) = raw else {
        return Fact::Missing;
    };
    if raw.len() > 256 {
        return Fact::Unknown;
    }
    let text = raw.trim();
    if text.is_empty() {
        return Fact::Missing;
    }
    let stages = match provider {
        TournamentProvider::ChessCom => {
            let mut out = Vec::new();
            let mut parts = text.split(':').peekable();
            while let Some(part) = parts.next() {
                if out.len() == 8 {
                    return Fact::Unknown;
                }
                let Some(stage) = parse_provider_stage(part) else {
                    return Fact::Unknown;
                };
                if parts.peek().is_some() && stage.moves.is_none() {
                    return Fact::Unknown;
                }
                out.push(stage);
            }
            out
        }
        TournamentProvider::ChessResults => {
            let Some(stage) = parse_export_stage(text) else {
                return Fact::Unknown;
            };
            vec![stage]
        }
        _ => return Fact::Unknown,
    };
    Fact::Value(TimeControl {
        compact: compact(&stages),
        stages,
    })
}
