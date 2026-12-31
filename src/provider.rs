//! Optional, network-free provider reference helpers for Chess-results URLs and responses.
//!
//! PlyResults never performs HTTP requests, DNS lookups, or caching. Consumers own
//! network transport, rate limiting, and storage, and may optionally use these pure
//! helpers to validate chess-results tournament identifiers and classify export responses.

use crate::error::PlyResultsError;
use serde::{Deserialize, Serialize};

/// Canonical validated reference to a Chess-results tournament export view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChessResultsRef {
    /// Numeric tournament identifier (`tnr`), e.g. `"1470206"`.
    pub tnr: String,
    /// View / table code (`art`), e.g. `0` (starting/team standings), `1` (standings),
    /// `2` (pairings), `3` (board pairings), `9` (player card), `14` (round schedule).
    pub art: u32,
    /// Optional validated numeric round selector (`rd`).
    pub round: Option<u32>,
    /// Language code (`lan`, 0 is valid; defaults to 1 when absent).
    pub language: u32,
}

/// Check whether a host name is an allowlisted Chess-results domain.
///
/// Accepts `chess-results.com`, `chessresults.com`, and `s{N}.chess-results.com`
/// (where `N` is 1–3 ASCII digits). Rejects arbitrary domains, credentials, and IP literals.
#[must_use]
pub fn is_allowed_chess_results_host(host: &str) -> bool {
    let lower = host.trim().to_ascii_lowercase();
    if lower == "chess-results.com"
        || lower == "www.chess-results.com"
        || lower == "chessresults.com"
        || lower == "www.chessresults.com"
    {
        return true;
    }
    if let Some(sub) = lower.strip_suffix(".chess-results.com")
        && let Some(digits) = sub.strip_prefix('s')
    {
        return !digits.is_empty()
            && digits.len() <= 3
            && digits.bytes().all(|b| b.is_ascii_digit());
    }
    false
}

/// Supported Chess-results `art` view codes in 0.1.0.
pub const SUPPORTED_ART_CODES: [u32; 6] = [0, 1, 2, 3, 9, 14];

/// Parse and validate a Chess-results tournament URL into a canonical [`ChessResultsRef`].
/// Also accepts the exact legacy `/tnrWZ.aspx?tno=<digits>` form with one positive identifier.
///
/// Rejects:
/// - Non-HTTP/HTTPS schemes or embedded credentials (`user:pass@host`)
/// - Non-allowlisted hosts or malformed/non-numeric ports
/// - Malformed tournament paths (such as `/tnr123garbage` or missing `.aspx` / trailing garbage)
/// - Malformed recognized query parameters (`art=wat`, `rd=abc`, `lan=foo`)
/// - Ambiguous duplicate view/round/language parameters (`art=2&art=9`)
/// - Unsupported `art` codes (does not silently substitute another view)
pub fn parse_chess_results_url(url: &str) -> Result<ChessResultsRef, PlyResultsError> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(PlyResultsError::invalid_input(
            "URL must not be empty",
            "empty_url",
        ));
    }
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| {
            PlyResultsError::invalid_input(
                "URL must start with https:// or http://",
                "invalid_url_scheme",
            )
        })?;

    let (authority, path_and_query) = match rest.find('/') {
        Some(pos) => (&rest[..pos], &rest[pos..]),
        None => {
            return Err(PlyResultsError::invalid_input(
                "URL is missing a tournament path",
                "missing_tnr",
            ));
        }
    };

    if authority.is_empty() || authority.contains('@') || authority.contains('[') {
        return Err(PlyResultsError::invalid_input(
            "URL authority contains credentials or disallowed host syntax",
            "disallowed_url_authority",
        ));
    }

    let host = match authority.split_once(':') {
        Some((h, port_str)) => {
            if port_str.is_empty()
                || !port_str.bytes().all(|b| b.is_ascii_digit())
                || port_str.parse::<u16>().is_err()
            {
                return Err(PlyResultsError::invalid_input(
                    format!("invalid port in URL authority '{authority}'"),
                    "invalid_url_port",
                ));
            }
            h
        }
        None => authority,
    };

    if !is_allowed_chess_results_host(host) {
        return Err(PlyResultsError::invalid_input(
            format!("host '{host}' is not an allowlisted chess-results domain"),
            "disallowed_host",
        ));
    }

    let (path, query) = match path_and_query.split_once('?') {
        Some((p, q)) => (p, q.split('#').next().unwrap_or("")),
        None => (path_and_query.split('#').next().unwrap_or(""), ""),
    };

    let lower_path = path.to_ascii_lowercase();
    let seg = lower_path.strip_prefix('/').unwrap_or(&lower_path);
    let legacy = seg == "tnrwz.aspx";
    let after_tnr = seg.strip_prefix("tnr").ok_or_else(|| {
        PlyResultsError::invalid_input(
            format!("URL path '{path}' must be /tnr<digits>.aspx"),
            "missing_tnr",
        )
    })?;

    let (digits_part, suffix) = match after_tnr.find('.') {
        Some(dot) => (&after_tnr[..dot], &after_tnr[dot..]),
        None => (after_tnr, ""),
    };
    if !legacy
        && (digits_part.is_empty()
            || digits_part.len() > 12
            || !digits_part.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(PlyResultsError::invalid_input(
            format!("malformed tournament identifier in path '{path}'"),
            "invalid_tnr",
        ));
    }
    if !suffix.is_empty() && suffix != ".aspx" {
        return Err(PlyResultsError::invalid_input(
            format!("unexpected path suffix '{suffix}' in '{path}'"),
            "invalid_tnr_path",
        ));
    }

    let mut legacy_tno = None;
    let mut art: Option<u32> = None;
    let mut round: Option<u32> = None;
    let mut language: Option<u32> = None;

    if !query.is_empty() {
        for pair in query.split('&') {
            if pair.is_empty() {
                return Err(PlyResultsError::invalid_input(
                    "empty query parameter segment in URL",
                    "malformed_query_param",
                ));
            }
            let (k, v) = pair.split_once('=').ok_or_else(|| {
                PlyResultsError::invalid_input(
                    format!("malformed query parameter '{pair}'"),
                    "malformed_query_param",
                )
            })?;
            match k.to_ascii_lowercase().as_str() {
                "tno" => {
                    if !legacy
                        || legacy_tno.is_some()
                        || v.is_empty()
                        || v.len() > 12
                        || !v.bytes().all(|b| b.is_ascii_digit())
                        || v.bytes().all(|b| b == b'0')
                    {
                        return Err(PlyResultsError::invalid_input(
                            "Invalid or ambiguous legacy tournament number",
                            "invalid_tnr",
                        ));
                    }
                    legacy_tno = Some(v);
                }
                "art" => {
                    let parsed = v.parse::<u32>().map_err(|_| {
                        PlyResultsError::invalid_input(
                            format!("malformed art parameter '{v}'"),
                            "invalid_art_param",
                        )
                    })?;
                    if !SUPPORTED_ART_CODES.contains(&parsed) {
                        return Err(PlyResultsError::invalid_input(
                            format!("unsupported art view code '{parsed}'"),
                            "unsupported_art_code",
                        ));
                    }
                    if let Some(prev) = art
                        && prev != parsed
                    {
                        return Err(PlyResultsError::invalid_input(
                            format!("ambiguous duplicate art parameters: {prev} and {parsed}"),
                            "ambiguous_art_param",
                        ));
                    }
                    art = Some(parsed);
                }
                "rd" => {
                    let parsed = v.parse::<u32>().map_err(|_| {
                        PlyResultsError::invalid_input(
                            format!("malformed rd parameter '{v}'"),
                            "invalid_round_param",
                        )
                    })?;
                    if parsed == 0 {
                        return Err(PlyResultsError::invalid_input(
                            "round number (rd) must be >= 1",
                            "invalid_round_param",
                        ));
                    }
                    if let Some(prev) = round
                        && prev != parsed
                    {
                        return Err(PlyResultsError::invalid_input(
                            format!("ambiguous duplicate rd parameters: {prev} and {parsed}"),
                            "ambiguous_round_param",
                        ));
                    }
                    round = Some(parsed);
                }
                "lan" => {
                    let parsed = v.parse::<u32>().map_err(|_| {
                        PlyResultsError::invalid_input(
                            format!("malformed lan parameter '{v}'"),
                            "invalid_language_param",
                        )
                    })?;
                    if let Some(prev) = language
                        && prev != parsed
                    {
                        return Err(PlyResultsError::invalid_input(
                            format!("ambiguous duplicate lan parameters: {prev} and {parsed}"),
                            "ambiguous_language_param",
                        ));
                    }
                    language = Some(parsed);
                }
                _ => {}
            }
        }
    }

    Ok(ChessResultsRef {
        tnr: if legacy {
            legacy_tno
                .ok_or_else(|| {
                    PlyResultsError::invalid_input(
                        "Legacy tournament URL requires one positive tno",
                        "missing_tnr",
                    )
                })?
                .to_owned()
        } else {
            digits_part.to_owned()
        },
        art: art.unwrap_or(0),
        round,
        language: language.unwrap_or(1),
    })
}

/// Build a canonical Chess-results XLSX export URL for a validated [`ChessResultsRef`].
///
/// Always targets canonical `https://chess-results.com` with `prt=4&excel=2010`.
pub fn build_chess_results_export_url(
    reference: &ChessResultsRef,
) -> Result<String, PlyResultsError> {
    if reference.tnr.is_empty()
        || reference.tnr.len() > 12
        || !reference.tnr.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(PlyResultsError::invalid_input(
            "tournament identifier (tnr) must be 1 to 12 ASCII digits",
            "invalid_tnr",
        ));
    }
    if !SUPPORTED_ART_CODES.contains(&reference.art) {
        return Err(PlyResultsError::invalid_input(
            format!("unsupported art view code '{}'", reference.art),
            "unsupported_art_code",
        ));
    }
    if reference.round == Some(0) {
        return Err(PlyResultsError::invalid_input(
            "round number (rd) must be >= 1",
            "invalid_round_param",
        ));
    }
    let mut url = format!(
        "https://chess-results.com/tnr{}.aspx?lan={}&zeilen=0&turdet=NO&flag=NO&art={}",
        reference.tnr, reference.language, reference.art
    );
    if let Some(rd) = reference.round {
        url.push_str(&format!("&rd={rd}"));
    }
    url.push_str("&prt=4&excel=2010");
    Ok(url)
}

/// Classify a Chess-results export HTTP response before decoding it as `.xlsx`.
pub fn classify_export_response(content_type: &str, bytes: &[u8]) -> Result<(), PlyResultsError> {
    if bytes.is_empty() {
        return Err(PlyResultsError::not_published(
            "export response body is empty (table not published)",
            "empty_export_body",
        ));
    }
    if content_type.to_ascii_lowercase().contains("text/html") {
        return Err(PlyResultsError::not_published(
            "export endpoint returned HTML instead of an .xlsx spreadsheet (table not published)",
            "html_not_published",
        ));
    }
    if !bytes.starts_with(b"PK") {
        let sample_len = bytes.len().min(512);
        let sample = String::from_utf8_lossy(&bytes[..sample_len]).to_ascii_lowercase();
        if sample.contains("<html")
            || sample.contains("<!doctype html")
            || sample.contains("record not found")
        {
            return Err(PlyResultsError::not_published(
                "export body contains an HTML page instead of an .xlsx archive (table not published)",
                "html_not_published",
            ));
        }
        return Err(PlyResultsError::invalid_archive(
            "export response is neither an .xlsx ZIP archive nor an HTML not-published notice",
            "not_a_zip_archive",
        ));
    }
    Ok(())
}
