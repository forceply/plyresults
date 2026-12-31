//! Bounded, progressive-limit OOXML `.xlsx` ZIP and XML decoder.
//!
//! Security and resource model:
//! - Pure safe Rust (`#![forbid(unsafe_code)]`) with streaming `miniz_oxide` DEFLATE
//!   and `quick-xml` event parsing.
//! - Never extracts to the filesystem, never evaluates macros/formulas/external links,
//!   and rejects `<!DOCTYPE>` / DTD declarations.
//! - Decompresses only workbook metadata, relationships, optional shared strings, and
//!   the first worksheet; embedded images/drawings/macros are never decompressed.
//! - Enforces compressed input size, entry count, per-entry and aggregate decompressed
//!   bytes, compression ratio, XML depth/events, shared-string count, row/column/cell
//!   bounds, and working-memory caps *progressively before allocation*.

use crate::error::PlyResultsError;
use crate::limits::ParseLimits;
use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

const EOCD_SIG: u32 = 0x0605_4b50;
const CD_SIG: u32 = 0x0201_4b50;
const LFH_SIG: u32 = 0x0403_4b50;
const RATIO_GRACE_BYTES: usize = 64 * 1024;
const INFLATE_CHUNK_SIZE: usize = 16 * 1024;
const OLE2_MAGIC: &[u8; 8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// Read the first worksheet of an `.xlsx` archive into a grid of trimmed cell strings
/// using [`ParseLimits::default()`].
pub fn read_xlsx_sheet(bytes: &[u8]) -> Result<Vec<Vec<String>>, PlyResultsError> {
    read_xlsx_sheet_with_limits(bytes, &ParseLimits::default())
}

/// Read the first worksheet of an `.xlsx` archive into a grid of trimmed cell strings
/// while enforcing explicit progressive [`ParseLimits`].
pub fn read_xlsx_sheet_with_limits(
    bytes: &[u8],
    limits: &ParseLimits,
) -> Result<Vec<Vec<String>>, PlyResultsError> {
    limits.validate()?;
    if bytes.len() > limits.max_input_bytes {
        return Err(PlyResultsError::resource_limit(
            format!(
                "input archive size {} exceeds max_input_bytes {}",
                bytes.len(),
                limits.max_input_bytes
            ),
            "input_size_limit",
        ));
    }
    if bytes.is_empty() {
        return Err(PlyResultsError::invalid_archive(
            "input archive is empty",
            "empty_input",
        ));
    }

    classify_non_zip_magic(bytes)?;

    let archive = BoundedZipArchive::parse(bytes, limits)?;
    if archive.contains("xl/workbook.bin") {
        return Err(PlyResultsError::unsupported_format(
            "binary .xlsb workbooks are not supported; expected OOXML .xlsx",
            "xlsb_unsupported",
        ));
    }

    let mut total_decompressed = 0usize;
    // A per-workbook inflater is allocated only if a compressed member is
    // actually read. Each independent member gets a full reset (including
    // the history dictionary), never reusing state across workbook calls.
    let mut inflater = None;

    let (sheet_path, shared_strings_path) =
        resolve_workbook_targets(&archive, limits, &mut total_decompressed, &mut inflater)?;

    let shared_strings = if let Some(ss_path) = shared_strings_path {
        if archive.contains(&ss_path) {
            let ss_bytes =
                archive.read_entry(&ss_path, limits, &mut total_decompressed, &mut inflater)?;
            let ss_xml = decode_utf8_xml(&ss_bytes, &ss_path)?;
            parse_shared_strings_xml(ss_xml, limits)?
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    if !archive.contains(&sheet_path) {
        return Err(PlyResultsError::invalid_archive(
            format!("worksheet entry '{sheet_path}' not found in archive"),
            "missing_worksheet",
        ));
    }

    let sheet_bytes =
        archive.read_entry(&sheet_path, limits, &mut total_decompressed, &mut inflater)?;
    let sheet_xml = decode_utf8_xml(&sheet_bytes, &sheet_path)?;
    parse_worksheet_xml(sheet_xml, &shared_strings, limits)
}

fn classify_non_zip_magic(bytes: &[u8]) -> Result<(), PlyResultsError> {
    if bytes.starts_with(OLE2_MAGIC) {
        return Err(PlyResultsError::unsupported_format(
            "legacy binary .xls (OLE2) spreadsheets are not supported; expected OOXML .xlsx",
            "legacy_xls",
        ));
    }
    if bytes.starts_with(b"%PDF-") {
        return Err(PlyResultsError::unsupported_format(
            "PDF input is not supported; expected OOXML .xlsx",
            "pdf_input",
        ));
    }
    let trimmed = strip_utf8_bom_bytes(bytes);
    let prefix_start = trimmed
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(trimmed.len());
    let sample = &trimmed[prefix_start..trimmed.len().min(prefix_start + 64)];
    if starts_with_ascii_ignore_case(sample, b"<!doctype html")
        || starts_with_ascii_ignore_case(sample, b"<html")
    {
        return Err(PlyResultsError::unsupported_format(
            "HTML document received instead of an .xlsx spreadsheet archive",
            "html_input",
        ));
    }
    if !bytes.starts_with(b"PK") {
        return Err(PlyResultsError::invalid_archive(
            "input does not start with a ZIP archive signature",
            "not_a_zip_archive",
        ));
    }
    Ok(())
}

fn strip_utf8_bom_bytes(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
}

fn starts_with_ascii_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.len() >= needle.len() && haystack[..needle.len()].eq_ignore_ascii_case(needle)
}

fn decode_utf8_xml<'a>(bytes: &'a [u8], entry_name: &str) -> Result<&'a str, PlyResultsError> {
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        return Err(PlyResultsError::unsupported_format(
            format!("XML entry '{entry_name}' uses unsupported UTF-16 encoding"),
            "unsupported_xml_encoding",
        ));
    }
    let body = strip_utf8_bom_bytes(bytes);
    let text = std::str::from_utf8(body).map_err(|e| {
        PlyResultsError::invalid_xml(
            format!("XML entry '{entry_name}' is not valid UTF-8: {e}"),
            "invalid_utf8",
        )
    })?;
    Ok(text)
}

// ---------------------------------------------------------------------------
// Minimal, pure-safe-Rust bounded ZIP reader
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct ZipEntryMeta {
    name: String,
    flags: u16,
    method: u16,
    crc32: u32,
    compressed_size: u32,
    uncompressed_size: u32,
    local_header_offset: u32,
}

struct BoundedZipArchive<'a> {
    bytes: &'a [u8],
    entries: HashMap<String, ZipEntryMeta>,
}

impl<'a> BoundedZipArchive<'a> {
    fn parse(bytes: &'a [u8], limits: &ParseLimits) -> Result<Self, PlyResultsError> {
        if bytes.len() < 22 {
            return Err(PlyResultsError::invalid_archive(
                "archive is too short to contain a ZIP end-of-central-directory record",
                "truncated_zip",
            ));
        }
        let eocd_pos = find_eocd(bytes)?;
        let disk_no = read_u16_le(bytes, eocd_pos + 4)?;
        let cd_disk = read_u16_le(bytes, eocd_pos + 6)?;
        let entries_on_disk = read_u16_le(bytes, eocd_pos + 8)?;
        let entries_total = read_u16_le(bytes, eocd_pos + 10)?;
        let cd_size = read_u32_le(bytes, eocd_pos + 12)?;
        let cd_offset = read_u32_le(bytes, eocd_pos + 16)?;

        if disk_no != 0 || cd_disk != 0 {
            return Err(PlyResultsError::unsupported_format(
                "multi-disk ZIP archives are not supported",
                "multidisk_zip",
            ));
        }
        if entries_total == u16::MAX || cd_size == u32::MAX || cd_offset == u32::MAX {
            return Err(PlyResultsError::unsupported_format(
                "ZIP64 archives are not supported within bounded tournament export limits",
                "zip64_unsupported",
            ));
        }
        if entries_on_disk != entries_total {
            return Err(PlyResultsError::invalid_archive(
                "inconsistent ZIP central directory entry counts",
                "inconsistent_eocd",
            ));
        }
        if usize::from(entries_total) > limits.max_zip_entries {
            return Err(PlyResultsError::resource_limit(
                format!(
                    "ZIP archive declares {} entries, exceeding max_zip_entries {}",
                    entries_total, limits.max_zip_entries
                ),
                "zip_entry_count_limit",
            ));
        }

        let cd_start = usize::try_from(cd_offset).map_err(|_| {
            PlyResultsError::invalid_archive("ZIP central directory offset overflow", "bad_cd")
        })?;
        let cd_len = usize::try_from(cd_size).map_err(|_| {
            PlyResultsError::invalid_archive("ZIP central directory size overflow", "bad_cd")
        })?;
        let cd_end = cd_start.checked_add(cd_len).ok_or_else(|| {
            PlyResultsError::invalid_archive("ZIP central directory range overflow", "bad_cd")
        })?;
        if cd_end > eocd_pos {
            return Err(PlyResultsError::invalid_archive(
                "ZIP central directory extends past EOCD record",
                "truncated_central_directory",
            ));
        }

        let mut entries = HashMap::with_capacity(usize::from(entries_total).min(256));
        let mut seen_lower = HashSet::with_capacity(usize::from(entries_total).min(256));
        let mut cursor = cd_start;
        for _ in 0..entries_total {
            if cursor.checked_add(46).is_none_or(|end| end > cd_end) {
                return Err(PlyResultsError::invalid_archive(
                    "truncated ZIP central directory entry",
                    "truncated_central_directory",
                ));
            }
            let sig = read_u32_le(bytes, cursor)?;
            if sig != CD_SIG {
                return Err(PlyResultsError::invalid_archive(
                    "invalid ZIP central directory entry signature",
                    "bad_cd_signature",
                ));
            }
            let flags = read_u16_le(bytes, cursor + 8)?;
            let method = read_u16_le(bytes, cursor + 10)?;
            let crc32 = read_u32_le(bytes, cursor + 16)?;
            let compressed_size = read_u32_le(bytes, cursor + 20)?;
            let uncompressed_size = read_u32_le(bytes, cursor + 24)?;
            let name_len = usize::from(read_u16_le(bytes, cursor + 28)?);
            let extra_len = usize::from(read_u16_le(bytes, cursor + 30)?);
            let comment_len = usize::from(read_u16_le(bytes, cursor + 32)?);
            let local_header_offset = read_u32_le(bytes, cursor + 42)?;

            let name_start = cursor + 46;
            let name_end = name_start.checked_add(name_len).ok_or_else(|| {
                PlyResultsError::invalid_archive("ZIP entry name length overflow", "bad_cd")
            })?;
            let next_cursor = name_end
                .checked_add(extra_len)
                .and_then(|v| v.checked_add(comment_len))
                .ok_or_else(|| {
                    PlyResultsError::invalid_archive("ZIP entry metadata overflow", "bad_cd")
                })?;
            if next_cursor > cd_end {
                return Err(PlyResultsError::invalid_archive(
                    "ZIP central directory entry extends past central directory end",
                    "truncated_central_directory",
                ));
            }
            let name = std::str::from_utf8(&bytes[name_start..name_end]).map_err(|_| {
                PlyResultsError::invalid_archive(
                    "ZIP entry name is not valid UTF-8",
                    "invalid_entry_name_utf8",
                )
            })?;
            validate_zip_entry_name(name)?;

            let lowered = name.to_ascii_lowercase();
            if !seen_lower.insert(lowered) {
                return Err(PlyResultsError::invalid_archive(
                    format!("duplicate ZIP entry '{name}'"),
                    "duplicate_zip_entry",
                ));
            }

            let lfh_off = usize::try_from(local_header_offset).map_err(|_| {
                PlyResultsError::invalid_archive("local header offset overflow", "bad_local_header")
            })?;
            if lfh_off >= cd_start {
                return Err(PlyResultsError::invalid_archive(
                    format!("ZIP entry '{name}' local header overlaps central directory"),
                    "bad_local_header",
                ));
            }

            entries.insert(
                name.to_string(),
                ZipEntryMeta {
                    name: name.to_string(),
                    flags,
                    method,
                    crc32,
                    compressed_size,
                    uncompressed_size,
                    local_header_offset,
                },
            );
            cursor = next_cursor;
        }

        if cursor != cd_end {
            return Err(PlyResultsError::invalid_archive(
                "trailing unparsed bytes inside ZIP central directory",
                "inconsistent_central_directory",
            ));
        }

        Ok(Self { bytes, entries })
    }

    fn contains(&self, name: &str) -> bool {
        self.entries.contains_key(name)
    }

    fn read_entry(
        &self,
        name: &str,
        limits: &ParseLimits,
        total_decompressed: &mut usize,
        inflater: &mut Option<Box<InflateState>>,
    ) -> Result<Vec<u8>, PlyResultsError> {
        let meta = self.entries.get(name).ok_or_else(|| {
            PlyResultsError::invalid_archive(
                format!("ZIP entry '{name}' does not exist"),
                "missing_zip_entry",
            )
        })?;

        if (meta.flags & 0x0001) != 0 {
            return Err(PlyResultsError::unsupported_format(
                format!("ZIP entry '{name}' is encrypted"),
                "encrypted_zip_entry",
            ));
        }
        if meta.method != 0 && meta.method != 8 {
            return Err(PlyResultsError::unsupported_format(
                format!(
                    "ZIP entry '{name}' uses unsupported compression method {}",
                    meta.method
                ),
                "unsupported_compression_method",
            ));
        }

        let declared_uncompressed = usize::try_from(meta.uncompressed_size).map_err(|_| {
            PlyResultsError::resource_limit(
                "declared uncompressed entry size overflows usize",
                "entry_uncompressed_limit",
            )
        })?;
        let declared_compressed = usize::try_from(meta.compressed_size).map_err(|_| {
            PlyResultsError::resource_limit(
                "declared compressed entry size overflows usize",
                "input_size_limit",
            )
        })?;

        if declared_uncompressed > limits.max_entry_uncompressed_bytes {
            return Err(PlyResultsError::resource_limit(
                format!(
                    "entry '{name}' declared uncompressed size {} exceeds limit {}",
                    declared_uncompressed, limits.max_entry_uncompressed_bytes
                ),
                "entry_uncompressed_limit",
            ));
        }
        if total_decompressed
            .checked_add(declared_uncompressed)
            .is_none_or(|sum| sum > limits.max_total_uncompressed_bytes)
        {
            return Err(PlyResultsError::resource_limit(
                format!(
                    "reading entry '{name}' would exceed max_total_uncompressed_bytes {}",
                    limits.max_total_uncompressed_bytes
                ),
                "total_uncompressed_limit",
            ));
        }
        if declared_uncompressed > RATIO_GRACE_BYTES
            && (declared_compressed == 0
                || (declared_uncompressed as u64)
                    > (declared_compressed as u64)
                        .saturating_mul(u64::from(limits.max_compression_ratio)))
        {
            return Err(PlyResultsError::resource_limit(
                format!(
                    "entry '{name}' declared compression ratio exceeds max_compression_ratio {}x",
                    limits.max_compression_ratio
                ),
                "zip_ratio_limit",
            ));
        }

        let lfh = usize::try_from(meta.local_header_offset).map_err(|_| {
            PlyResultsError::invalid_archive("local header offset overflow", "bad_local_header")
        })?;
        if lfh.checked_add(30).is_none_or(|end| end > self.bytes.len()) {
            return Err(PlyResultsError::invalid_archive(
                format!("truncated local file header for '{name}'"),
                "truncated_local_header",
            ));
        }
        if read_u32_le(self.bytes, lfh)? != LFH_SIG {
            return Err(PlyResultsError::invalid_archive(
                format!("invalid local file header signature for '{name}'"),
                "bad_local_header",
            ));
        }
        let lfh_flags = read_u16_le(self.bytes, lfh + 6)?;
        let lfh_method = read_u16_le(self.bytes, lfh + 8)?;
        let lfh_crc32 = read_u32_le(self.bytes, lfh + 14)?;
        let lfh_compressed = read_u32_le(self.bytes, lfh + 18)?;
        let lfh_uncompressed = read_u32_le(self.bytes, lfh + 22)?;
        let lfh_name_len = usize::from(read_u16_le(self.bytes, lfh + 26)?);
        let lfh_extra_len = usize::from(read_u16_le(self.bytes, lfh + 28)?);

        if lfh_method != meta.method {
            return Err(PlyResultsError::invalid_archive(
                format!("local header method mismatch for '{name}'"),
                "local_header_mismatch",
            ));
        }
        if (lfh_flags & 0x0008) == 0
            && (meta.flags & 0x0008) == 0
            && (lfh_crc32 != meta.crc32
                || lfh_compressed != meta.compressed_size
                || lfh_uncompressed != meta.uncompressed_size)
        {
            return Err(PlyResultsError::invalid_archive(
                format!("local header size/CRC disagrees with central directory for '{name}'"),
                "dishonest_local_header",
            ));
        }

        let lfh_name_start = lfh + 30;
        let lfh_name_end = lfh_name_start.checked_add(lfh_name_len).ok_or_else(|| {
            PlyResultsError::invalid_archive("local header name overflow", "bad_local_header")
        })?;
        let data_start = lfh_name_end.checked_add(lfh_extra_len).ok_or_else(|| {
            PlyResultsError::invalid_archive("local header extra overflow", "bad_local_header")
        })?;
        let data_end = data_start.checked_add(declared_compressed).ok_or_else(|| {
            PlyResultsError::invalid_archive("compressed data range overflow", "truncated_zip")
        })?;
        if data_end > self.bytes.len() {
            return Err(PlyResultsError::invalid_archive(
                format!("truncated entry data for '{name}'"),
                "truncated_entry_data",
            ));
        }
        if &self.bytes[lfh_name_start..lfh_name_end] != meta.name.as_bytes() {
            return Err(PlyResultsError::invalid_archive(
                format!("local header filename disagrees with central directory for '{name}'"),
                "local_header_mismatch",
            ));
        }

        let payload = &self.bytes[data_start..data_end];
        if meta.method == 0 {
            if declared_compressed != declared_uncompressed {
                return Err(PlyResultsError::invalid_archive(
                    format!("stored entry '{name}' compressed/uncompressed sizes differ"),
                    "stored_size_mismatch",
                ));
            }
            let actual_crc = crc32_ieee(payload);
            if actual_crc != meta.crc32 {
                return Err(PlyResultsError::invalid_archive(
                    format!(
                        "CRC-32 mismatch for '{name}': expected {:#010x}, got {:#010x}",
                        meta.crc32, actual_crc
                    ),
                    "crc_mismatch",
                ));
            }
            *total_decompressed =
                total_decompressed
                    .checked_add(payload.len())
                    .ok_or_else(|| {
                        PlyResultsError::resource_limit(
                            "aggregate decompressed size overflow",
                            "total_uncompressed_limit",
                        )
                    })?;
            if *total_decompressed > limits.max_total_uncompressed_bytes {
                return Err(PlyResultsError::resource_limit(
                    format!(
                        "aggregate decompressed bytes exceed limit {}",
                        limits.max_total_uncompressed_bytes
                    ),
                    "total_uncompressed_limit",
                ));
            }
            return Ok(payload.to_vec());
        }

        // Streaming raw DEFLATE decompression with progressive bounds.
        // The library's full reset clears the dictionary and decompressor
        // state, giving independent ZIP members the same starting semantics
        // as a freshly allocated inflater.
        let state = match inflater {
            Some(state) => {
                state.reset(DataFormat::Raw);
                state
            }
            slot @ None => slot.insert(InflateState::new_boxed(DataFormat::Raw)),
        };
        let mut out = Vec::with_capacity(declared_uncompressed.min(64 * 1024));
        let mut scratch = [0u8; INFLATE_CHUNK_SIZE];
        let mut in_pos = 0usize;
        let mut running_crc = 0xFFFF_FFFFu32;

        loop {
            let flush = if in_pos >= payload.len() {
                MZFlush::Finish
            } else {
                MZFlush::None
            };
            let res = inflate(state, &payload[in_pos..], &mut scratch, flush);
            in_pos += res.bytes_consumed;

            if res.bytes_written > 0 {
                let chunk = &scratch[..res.bytes_written];
                let next_entry_len = out.len().checked_add(chunk.len()).ok_or_else(|| {
                    PlyResultsError::resource_limit(
                        "entry decompressed size overflow",
                        "entry_uncompressed_limit",
                    )
                })?;
                if next_entry_len > limits.max_entry_uncompressed_bytes {
                    return Err(PlyResultsError::resource_limit(
                        format!(
                            "entry '{name}' actual decompressed bytes exceeded max_entry_uncompressed_bytes {}",
                            limits.max_entry_uncompressed_bytes
                        ),
                        "entry_uncompressed_limit",
                    ));
                }
                let next_total = total_decompressed.checked_add(chunk.len()).ok_or_else(|| {
                    PlyResultsError::resource_limit(
                        "aggregate decompressed size overflow",
                        "total_uncompressed_limit",
                    )
                })?;
                if next_total > limits.max_total_uncompressed_bytes {
                    return Err(PlyResultsError::resource_limit(
                        format!(
                            "aggregate actual decompressed bytes exceeded max_total_uncompressed_bytes {}",
                            limits.max_total_uncompressed_bytes
                        ),
                        "total_uncompressed_limit",
                    ));
                }
                if next_entry_len > RATIO_GRACE_BYTES {
                    let denom = in_pos.max(1) as u64;
                    let max_allowed = denom.saturating_mul(u64::from(limits.max_compression_ratio));
                    if (next_entry_len as u64) > max_allowed {
                        return Err(PlyResultsError::resource_limit(
                            format!(
                                "entry '{name}' actual compression ratio exceeded max_compression_ratio {}x",
                                limits.max_compression_ratio
                            ),
                            "zip_ratio_limit",
                        ));
                    }
                }
                running_crc = crc32_update(running_crc, chunk);
                out.extend_from_slice(chunk);
                *total_decompressed = next_total;
            }

            match res.status {
                Ok(MZStatus::StreamEnd) => break,
                Ok(MZStatus::Ok) => {
                    if res.bytes_consumed == 0 && res.bytes_written == 0 {
                        return Err(PlyResultsError::invalid_archive(
                            format!("truncated deflate stream in '{name}'"),
                            "truncated_deflate_stream",
                        ));
                    }
                }
                Ok(MZStatus::NeedDict) | Err(_) => {
                    return Err(PlyResultsError::invalid_archive(
                        format!("corrupt deflate stream in '{name}'"),
                        "deflate_error",
                    ));
                }
            }
        }

        if out.len() != declared_uncompressed {
            return Err(PlyResultsError::invalid_archive(
                format!(
                    "entry '{name}' actual uncompressed size {} does not match declared {}",
                    out.len(),
                    declared_uncompressed
                ),
                "uncompressed_size_mismatch",
            ));
        }
        let actual_crc = !running_crc;
        if actual_crc != meta.crc32 {
            return Err(PlyResultsError::invalid_archive(
                format!(
                    "CRC-32 mismatch for '{name}': expected {:#010x}, got {:#010x}",
                    meta.crc32, actual_crc
                ),
                "crc_mismatch",
            ));
        }

        Ok(out)
    }
}

fn find_eocd(bytes: &[u8]) -> Result<usize, PlyResultsError> {
    let min_pos = bytes.len().saturating_sub(22 + 65_535);
    let mut pos = bytes.len() - 22;
    loop {
        if read_u32_le(bytes, pos)? == EOCD_SIG {
            let comment_len = usize::from(read_u16_le(bytes, pos + 20)?);
            if pos + 22 + comment_len == bytes.len() {
                return Ok(pos);
            }
        }
        if pos == min_pos {
            break;
        }
        pos -= 1;
    }
    Err(PlyResultsError::invalid_archive(
        "ZIP end-of-central-directory record not found",
        "missing_eocd",
    ))
}

fn validate_zip_entry_name(name: &str) -> Result<(), PlyResultsError> {
    if name.is_empty()
        || name.contains('\0')
        || name.contains('\\')
        || name.starts_with('/')
        || (name.len() >= 2 && name.as_bytes()[1] == b':')
    {
        return Err(PlyResultsError::invalid_archive(
            format!("unsafe ZIP entry path '{name}'"),
            "unsafe_entry_path",
        ));
    }
    for segment in name.split('/') {
        if segment == ".." || segment == "." {
            return Err(PlyResultsError::invalid_archive(
                format!("path traversal segment in ZIP entry '{name}'"),
                "unsafe_entry_path",
            ));
        }
    }
    Ok(())
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Result<u16, PlyResultsError> {
    let slice = bytes.get(offset..offset + 2).ok_or_else(|| {
        PlyResultsError::invalid_archive("unexpected EOF in ZIP", "truncated_zip")
    })?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, PlyResultsError> {
    let slice = bytes.get(offset..offset + 4).ok_or_else(|| {
        PlyResultsError::invalid_archive("unexpected EOF in ZIP", "truncated_zip")
    })?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

const CRC32_TABLES: [[u32; 256]; 4] = {
    let mut tables = [[0u32; 256]; 4];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = if (c & 1) != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            j += 1;
        }
        tables[0][i] = c;
        i += 1;
    }
    let mut level = 1;
    while level < 4 {
        let mut index = 0;
        while index < 256 {
            let prior = tables[level - 1][index];
            tables[level][index] = tables[0][(prior & 0xff) as usize] ^ (prior >> 8);
            index += 1;
        }
        level += 1;
    }
    tables
};

fn crc32_update(mut state: u32, bytes: &[u8]) -> u32 {
    // Four-byte reflected IEEE CRC update; identical incremental state,
    // no alignment assumptions or unsafe loads.
    let (chunks, remainder) = bytes.as_chunks::<4>();
    for chunk in chunks {
        let word = state ^ u32::from_le_bytes(*chunk);
        let b = word.to_le_bytes();
        state = CRC32_TABLES[3][usize::from(b[0])]
            ^ CRC32_TABLES[2][usize::from(b[1])]
            ^ CRC32_TABLES[1][usize::from(b[2])]
            ^ CRC32_TABLES[0][usize::from(b[3])];
    }
    for &b in remainder {
        let idx = ((state ^ u32::from(b)) & 0xFF) as usize;
        state = CRC32_TABLES[0][idx] ^ (state >> 8);
    }
    state
}

fn crc32_ieee(bytes: &[u8]) -> u32 {
    !crc32_update(0xFFFF_FFFF, bytes)
}

// ---------------------------------------------------------------------------
// Workbook & relationship resolution
// ---------------------------------------------------------------------------

struct RelTarget {
    rel_type: String,
    target: String,
    external: bool,
}

fn resolve_workbook_targets(
    archive: &BoundedZipArchive<'_>,
    limits: &ParseLimits,
    total_decompressed: &mut usize,
    inflater: &mut Option<Box<InflateState>>,
) -> Result<(String, Option<String>), PlyResultsError> {
    if !archive.contains("xl/workbook.xml") {
        if archive.contains("xl/worksheets/sheet1.xml") {
            let ss = archive
                .contains("xl/sharedStrings.xml")
                .then(|| "xl/sharedStrings.xml".to_string());
            return Ok(("xl/worksheets/sheet1.xml".to_string(), ss));
        }
        return Err(PlyResultsError::invalid_archive(
            "archive contains neither xl/workbook.xml nor xl/worksheets/sheet1.xml",
            "missing_workbook",
        ));
    }

    let wb_bytes = archive.read_entry("xl/workbook.xml", limits, total_decompressed, inflater)?;
    let wb_xml = decode_utf8_xml(&wb_bytes, "xl/workbook.xml")?;
    let first_sheet_rid = parse_first_sheet_rid(wb_xml, limits)?;

    if !archive.contains("xl/_rels/workbook.xml.rels") {
        let ss = archive
            .contains("xl/sharedStrings.xml")
            .then(|| "xl/sharedStrings.xml".to_string());
        return Ok(("xl/worksheets/sheet1.xml".to_string(), ss));
    }

    let rels_bytes = archive.read_entry(
        "xl/_rels/workbook.xml.rels",
        limits,
        total_decompressed,
        inflater,
    )?;
    let rels_xml = decode_utf8_xml(&rels_bytes, "xl/_rels/workbook.xml.rels")?;
    let rels = parse_workbook_rels(rels_xml, limits)?;

    let sheet_path = match first_sheet_rid {
        Some(rid) => {
            let rel = rels.get(&rid).ok_or_else(|| {
                PlyResultsError::invalid_archive(
                    format!("first worksheet relationship '{rid}' not found in workbook.xml.rels"),
                    "missing_sheet_relationship",
                )
            })?;
            if rel.external {
                return Err(PlyResultsError::unsupported_format(
                    "external worksheet relationships are forbidden",
                    "external_sheet_reference",
                ));
            }
            if rel.rel_type.ends_with("/chartsheet") || rel.rel_type.ends_with("/dialogsheet") {
                return Err(PlyResultsError::unsupported_format(
                    "chartsheet/dialogsheet workbooks are not supported",
                    "non_worksheet_first_sheet",
                ));
            }
            resolve_xl_target(&rel.target)?
        }
        None => {
            return Err(PlyResultsError::unsupported_format(
                "workbook declares no worksheets",
                "no_worksheet",
            ));
        }
    };

    let mut shared_strings_path = None;
    for rel in rels.values() {
        if rel.rel_type.ends_with("/sharedStrings") {
            if rel.external {
                return Err(PlyResultsError::unsupported_format(
                    "external sharedStrings relationships are forbidden",
                    "external_shared_strings",
                ));
            }
            shared_strings_path = Some(resolve_xl_target(&rel.target)?);
            break;
        }
    }
    if shared_strings_path.is_none() && archive.contains("xl/sharedStrings.xml") {
        shared_strings_path = Some("xl/sharedStrings.xml".to_string());
    }

    Ok((sheet_path, shared_strings_path))
}

fn resolve_xl_target(raw_target: &str) -> Result<String, PlyResultsError> {
    if raw_target.is_empty() || raw_target.contains('\\') || raw_target.contains('\0') {
        return Err(PlyResultsError::invalid_archive(
            format!("invalid relationship target '{raw_target}'"),
            "unsafe_rel_target",
        ));
    }
    let normalized = raw_target
        .strip_prefix('/')
        .map_or_else(|| format!("xl/{raw_target}"), |abs| abs.to_string());
    let mut parts: Vec<&str> = Vec::new();
    for seg in normalized.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                return Err(PlyResultsError::invalid_archive(
                    format!("path traversal in relationship target '{raw_target}'"),
                    "unsafe_rel_target",
                ));
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        return Err(PlyResultsError::invalid_archive(
            "empty relationship target",
            "unsafe_rel_target",
        ));
    }
    Ok(parts.join("/"))
}

fn parse_first_sheet_rid(
    xml: &str,
    limits: &ParseLimits,
) -> Result<Option<String>, PlyResultsError> {
    let mut reader = new_strict_xml_reader(xml);
    let mut depth = 0usize;
    let mut events = 0usize;
    let mut first_rid = None;
    let mut saw_root = false;

    loop {
        let ev = next_xml_event(&mut reader, &mut events, limits)?;
        match ev {
            Event::Eof => break,
            Event::DocType(_) => {
                return Err(PlyResultsError::invalid_xml(
                    "DOCTYPE/DTD declarations are forbidden",
                    "forbidden_doctype",
                ));
            }
            Event::Start(e) => {
                depth += 1;
                check_depth(depth, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 1 {
                    if name != "workbook" {
                        return Err(PlyResultsError::invalid_xml(
                            format!("unexpected workbook root element '{name}'"),
                            "invalid_workbook_root",
                        ));
                    }
                    saw_root = true;
                } else if first_rid.is_none() && name == "sheet" {
                    first_rid = extract_sheet_rid(&e)?;
                }
            }
            Event::Empty(e) => {
                check_depth(depth + 1, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "workbook root must not be empty",
                        "invalid_workbook_root",
                    ));
                }
                if first_rid.is_none() && name == "sheet" {
                    first_rid = extract_sheet_rid(&e)?;
                }
            }
            Event::End(_) => {
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "unmatched closing tag in workbook.xml",
                        "malformed_xml_nesting",
                    ));
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if !saw_root || depth != 0 {
        return Err(PlyResultsError::invalid_xml(
            "truncated or unclosed XML in workbook.xml",
            "truncated_xml",
        ));
    }
    Ok(first_rid)
}

fn extract_sheet_rid(e: &BytesStart<'_>) -> Result<Option<String>, PlyResultsError> {
    for attr in e.attributes() {
        let attr = attr.map_err(|err| {
            PlyResultsError::invalid_xml(
                format!("malformed attribute in workbook.xml: {err}"),
                "malformed_xml",
            )
        })?;
        let key = attr.key.as_ref();
        if key == "r:id" || (local_name(key) == "id" && key.contains(':')) {
            let val: &str = attr.value.as_ref();
            return Ok(Some(unescape_xml_text(val)?.into_owned()));
        }
    }
    Ok(None)
}

fn parse_workbook_rels(
    xml: &str,
    limits: &ParseLimits,
) -> Result<HashMap<String, RelTarget>, PlyResultsError> {
    let mut reader = new_strict_xml_reader(xml);
    let mut depth = 0usize;
    let mut events = 0usize;
    let mut out = HashMap::new();
    let mut saw_root = false;

    loop {
        let ev = next_xml_event(&mut reader, &mut events, limits)?;
        match ev {
            Event::Eof => break,
            Event::DocType(_) => {
                return Err(PlyResultsError::invalid_xml(
                    "DOCTYPE/DTD declarations are forbidden",
                    "forbidden_doctype",
                ));
            }
            Event::Start(e) => {
                depth += 1;
                check_depth(depth, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 1 {
                    if name != "Relationships" {
                        return Err(PlyResultsError::invalid_xml(
                            format!("unexpected relationships root element '{name}'"),
                            "invalid_rels_root",
                        ));
                    }
                    saw_root = true;
                } else if name == "Relationship" {
                    collect_rel(&e, &mut out)?;
                }
            }
            Event::Empty(e) => {
                check_depth(depth + 1, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "relationships root must not be empty",
                        "invalid_rels_root",
                    ));
                }
                if name == "Relationship" {
                    collect_rel(&e, &mut out)?;
                }
            }
            Event::End(_) => {
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "unmatched closing tag in workbook.xml.rels",
                        "malformed_xml_nesting",
                    ));
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    if !saw_root || depth != 0 {
        return Err(PlyResultsError::invalid_xml(
            "truncated or unclosed XML in workbook.xml.rels",
            "truncated_xml",
        ));
    }
    Ok(out)
}

fn collect_rel(
    e: &BytesStart<'_>,
    out: &mut HashMap<String, RelTarget>,
) -> Result<(), PlyResultsError> {
    let mut id = None;
    let mut rel_type = String::new();
    let mut target = None;
    let mut external = false;

    for attr in e.attributes() {
        let attr = attr.map_err(|err| {
            PlyResultsError::invalid_xml(
                format!("malformed attribute in workbook.xml.rels: {err}"),
                "malformed_xml",
            )
        })?;
        let key = local_name(attr.key.as_ref());
        let val: &str = attr.value.as_ref();
        let val = unescape_xml_text(val)?.into_owned();
        match key {
            "Id" => id = Some(val),
            "Type" => rel_type = val,
            "Target" => target = Some(val),
            "TargetMode" => external = val.eq_ignore_ascii_case("external"),
            _ => {}
        }
    }

    if let (Some(id), Some(target)) = (id, target) {
        if out.contains_key(&id) {
            return Err(PlyResultsError::invalid_xml(
                format!("duplicate relationship Id '{id}' in workbook.xml.rels"),
                "duplicate_relationship_id",
            ));
        }
        out.insert(
            id,
            RelTarget {
                rel_type,
                target,
                external,
            },
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Streaming XML parsing (sharedStrings.xml and worksheet XML)
// ---------------------------------------------------------------------------

fn new_strict_xml_reader(xml: &str) -> Reader<&[u8]> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = true;
    reader.config_mut().expand_empty_elements = false;
    reader
}

fn next_xml_event<'a>(
    reader: &mut Reader<&'a [u8]>,
    events: &mut usize,
    limits: &ParseLimits,
) -> Result<Event<'a>, PlyResultsError> {
    *events = events.saturating_add(1);
    if *events > limits.max_xml_events {
        return Err(PlyResultsError::resource_limit(
            format!(
                "XML event count exceeded max_xml_events {}",
                limits.max_xml_events
            ),
            "xml_event_limit",
        ));
    }
    reader.read_event().map_err(|err| {
        PlyResultsError::invalid_xml(format!("malformed XML: {err}"), "malformed_xml")
    })
}

fn check_depth(depth: usize, limits: &ParseLimits) -> Result<(), PlyResultsError> {
    if depth > limits.max_xml_depth {
        return Err(PlyResultsError::resource_limit(
            format!(
                "XML nesting depth {} exceeded max_xml_depth {}",
                depth, limits.max_xml_depth
            ),
            "xml_depth_limit",
        ));
    }
    Ok(())
}

fn local_name(raw: &str) -> &str {
    // XML names are usually very short and unprefixed; a bounded byte
    // search avoids general-purpose memrchr dispatch on those names.
    let colon = if raw.len() <= 16 {
        raw.as_bytes().iter().rposition(|&b| b == b':')
    } else {
        raw.rfind(':')
    };
    match colon {
        Some(pos) => &raw[pos + 1..],
        None => raw,
    }
}

/// Unescape XML predefined entities, numeric character references, and legacy `&nbsp;`.
pub(crate) fn unescape_xml_text(raw: &str) -> Result<Cow<'_, str>, PlyResultsError> {
    if !raw.contains('&') {
        return Ok(Cow::Borrowed(raw));
    }
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    let bytes = raw.as_bytes();
    while i < bytes.len() {
        if bytes[i] != b'&' {
            let next_amp = raw[i..].find('&').map_or(bytes.len(), |rel| i + rel);
            out.push_str(&raw[i..next_amp]);
            i = next_amp;
            continue;
        }
        let rest = &raw[i + 1..];
        let Some(semi) = rest.find(';') else {
            return Err(PlyResultsError::invalid_xml(
                "unterminated XML entity reference",
                "invalid_xml_entity",
            ));
        };
        let entity = &rest[..semi];
        match entity {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            "nbsp" => out.push(' '),
            _ if entity.starts_with('#') => {
                let code = if let Some(hex) = entity
                    .strip_prefix("#x")
                    .or_else(|| entity.strip_prefix("#X"))
                {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    entity[1..].parse::<u32>().ok()
                };
                let ch = code.and_then(char::from_u32).ok_or_else(|| {
                    PlyResultsError::invalid_xml(
                        format!("invalid numeric XML character reference '&{entity};'"),
                        "invalid_char_ref",
                    )
                })?;
                if ch == '\0' {
                    return Err(PlyResultsError::invalid_xml(
                        "null character reference is forbidden in XML",
                        "invalid_char_ref",
                    ));
                }
                out.push(ch);
            }
            _ => {
                return Err(PlyResultsError::invalid_xml(
                    format!("unknown or external XML entity '&{entity};'"),
                    "unknown_xml_entity",
                ));
            }
        }
        i = i + 1 + semi + 1;
    }
    Ok(Cow::Owned(out))
}

/// Parse OOXML `xl/sharedStrings.xml` with strict progressive limits and structural completeness.
pub(crate) fn parse_shared_strings_xml(
    xml: &str,
    limits: &ParseLimits,
) -> Result<Vec<String>, PlyResultsError> {
    let mut reader = new_strict_xml_reader(xml);
    let mut depth = 0usize;
    let mut events = 0usize;
    let mut shared = Vec::new();
    let mut total_bytes = 0usize;
    let mut saw_root = false;

    let mut in_si = false;
    let mut in_t = false;
    let mut rph_depth = 0usize;
    let mut current = String::new();

    loop {
        let ev = next_xml_event(&mut reader, &mut events, limits)?;
        match ev {
            Event::Eof => break,
            Event::DocType(_) => {
                return Err(PlyResultsError::invalid_xml(
                    "DOCTYPE/DTD declarations are forbidden in sharedStrings.xml",
                    "forbidden_doctype",
                ));
            }
            Event::Start(e) => {
                depth += 1;
                check_depth(depth, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 1 {
                    if name != "sst" {
                        return Err(PlyResultsError::invalid_xml(
                            format!("unexpected sharedStrings root element '{name}'"),
                            "invalid_shared_strings_root",
                        ));
                    }
                    saw_root = true;
                } else if name == "si" && !in_si {
                    if shared.len() >= limits.max_shared_strings {
                        return Err(PlyResultsError::resource_limit(
                            format!(
                                "sharedStrings entry count exceeded max_shared_strings {}",
                                limits.max_shared_strings
                            ),
                            "shared_strings_limit",
                        ));
                    }
                    in_si = true;
                    current.clear();
                } else if in_si && name == "rPh" {
                    rph_depth += 1;
                } else if in_si && rph_depth == 0 && name == "t" {
                    in_t = true;
                }
            }
            Event::Empty(e) => {
                check_depth(depth + 1, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "sharedStrings root must not be empty",
                        "invalid_shared_strings_root",
                    ));
                }
                if name == "si" && !in_si {
                    if shared.len() >= limits.max_shared_strings {
                        return Err(PlyResultsError::resource_limit(
                            format!(
                                "sharedStrings entry count exceeded max_shared_strings {}",
                                limits.max_shared_strings
                            ),
                            "shared_strings_limit",
                        ));
                    }
                    shared.push(String::new());
                }
            }
            Event::Text(e) => {
                if in_si && in_t && rph_depth == 0 {
                    let raw: &str = e.as_ref();
                    let decoded = unescape_xml_text(raw)?;
                    append_bounded_text(&mut current, &decoded, &mut total_bytes, limits)?;
                }
            }
            Event::CData(e) => {
                if in_si && in_t && rph_depth == 0 {
                    let raw: &str = e.as_ref();
                    append_bounded_text(&mut current, raw, &mut total_bytes, limits)?;
                }
            }
            Event::GeneralRef(e) => {
                if in_si && in_t && rph_depth == 0 {
                    let raw: &str = e.as_ref();
                    let wrapped = format!("&{raw};");
                    let decoded = unescape_xml_text(&wrapped)?;
                    append_bounded_text(&mut current, &decoded, &mut total_bytes, limits)?;
                }
            }
            Event::End(e) => {
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "unmatched closing tag in sharedStrings.xml",
                        "malformed_xml_nesting",
                    ));
                }
                depth -= 1;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if name == "si" && in_si {
                    in_si = false;
                    in_t = false;
                    rph_depth = 0;
                    shared.push(std::mem::take(&mut current));
                } else if name == "rPh" && rph_depth > 0 {
                    rph_depth -= 1;
                } else if name == "t" && in_t {
                    in_t = false;
                }
            }
            _ => {}
        }
    }

    if !saw_root || depth != 0 || in_si {
        return Err(PlyResultsError::invalid_xml(
            "truncated or unclosed XML in sharedStrings.xml",
            "truncated_xml",
        ));
    }

    Ok(shared)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellType {
    Default,
    SharedString,
    InlineStr,
    Bool,
    FormulaStr,
    Error,
}

/// Parse OOXML worksheet XML (`sheet1.xml`) with strict progressive limits and
/// structural completeness validation (never returns partial rows on truncated/malformed XML).
pub(crate) fn parse_worksheet_xml(
    xml: &str,
    shared: &[String],
    limits: &ParseLimits,
) -> Result<Vec<Vec<String>>, PlyResultsError> {
    let mut reader = new_strict_xml_reader(xml);
    let mut depth = 0usize;
    let mut events = 0usize;
    let mut saw_root = false;
    let mut saw_sheet_data = false;

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut seen_row_nums: HashSet<u32> = HashSet::new();
    let mut total_cell_bytes = 0usize;

    let mut in_row = false;
    let mut current_row_num: Option<u32> = None;
    let mut current_row: Vec<String> = Vec::new();
    let mut seen_cols_in_row = SeenColumns::default();

    let mut in_cell = false;
    let mut cell_col: Option<usize> = None;
    let mut cell_type = CellType::Default;
    let mut in_v = false;
    let mut in_is = false;
    let mut in_is_t = false;
    let mut in_formula = false;
    let mut rph_depth = 0usize;
    let mut cell_buf = String::new();

    loop {
        let ev = next_xml_event(&mut reader, &mut events, limits)?;
        match ev {
            Event::Eof => break,
            Event::DocType(_) => {
                return Err(PlyResultsError::invalid_xml(
                    "DOCTYPE/DTD declarations are forbidden in worksheet XML",
                    "forbidden_doctype",
                ));
            }
            Event::Start(e) => {
                depth += 1;
                check_depth(depth, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 1 {
                    if name != "worksheet" {
                        return Err(PlyResultsError::invalid_xml(
                            format!("unexpected worksheet root element '{name}'"),
                            "invalid_worksheet_root",
                        ));
                    }
                    saw_root = true;
                } else if name == "sheetData" && depth == 2 {
                    saw_sheet_data = true;
                } else if name == "row" && !in_row {
                    if rows.len() >= limits.max_rows {
                        return Err(PlyResultsError::resource_limit(
                            format!("worksheet row count exceeded max_rows {}", limits.max_rows),
                            "row_limit",
                        ));
                    }
                    let row_num = parse_row_attr_r(&e, limits.max_rows)?;
                    if let Some(rn) = row_num
                        && !seen_row_nums.insert(rn)
                    {
                        return Err(PlyResultsError::invalid_xml(
                            format!("duplicate worksheet row index {rn}"),
                            "duplicate_row",
                        ));
                    }
                    in_row = true;
                    current_row_num = row_num;
                    current_row.clear();
                    seen_cols_in_row.clear();
                } else if in_row && !in_cell && name == "c" {
                    let (ref_coord, ctype) = parse_cell_attrs(&e, limits)?;
                    if let Some((col, row_ref)) = ref_coord {
                        if let Some(rn) = current_row_num
                            && row_ref != rn
                        {
                            return Err(PlyResultsError::invalid_xml(
                                format!(
                                    "cell reference row {row_ref} disagrees with enclosing row r={rn}"
                                ),
                                "inconsistent_cell_ref",
                            ));
                        }
                        cell_col = Some(col);
                    } else {
                        cell_col = None;
                    }
                    in_cell = true;
                    cell_type = ctype;
                    in_v = false;
                    in_is = false;
                    in_is_t = false;
                    in_formula = false;
                    rph_depth = 0;
                    cell_buf.clear();
                } else if in_cell {
                    match name {
                        "f" => in_formula = true,
                        "v" if !in_formula => in_v = true,
                        "is" if !in_formula => in_is = true,
                        "rPh" if in_is => rph_depth += 1,
                        "t" if in_is && rph_depth == 0 => in_is_t = true,
                        _ => {}
                    }
                }
            }
            Event::Empty(e) => {
                check_depth(depth + 1, limits)?;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "worksheet root must not be empty",
                        "invalid_worksheet_root",
                    ));
                }
                if name == "row" && !in_row {
                    if rows.len() >= limits.max_rows {
                        return Err(PlyResultsError::resource_limit(
                            format!("worksheet row count exceeded max_rows {}", limits.max_rows),
                            "row_limit",
                        ));
                    }
                    let row_num = parse_row_attr_r(&e, limits.max_rows)?;
                    if let Some(rn) = row_num
                        && !seen_row_nums.insert(rn)
                    {
                        return Err(PlyResultsError::invalid_xml(
                            format!("duplicate worksheet row index {rn}"),
                            "duplicate_row",
                        ));
                    }
                    rows.push(Vec::new());
                } else if in_row && !in_cell && name == "c" {
                    let (ref_coord, _ctype) = parse_cell_attrs(&e, limits)?;
                    if let Some((col, row_ref)) = ref_coord {
                        if let Some(rn) = current_row_num
                            && row_ref != rn
                        {
                            return Err(PlyResultsError::invalid_xml(
                                format!(
                                    "cell reference row {row_ref} disagrees with enclosing row r={rn}"
                                ),
                                "inconsistent_cell_ref",
                            ));
                        }
                        place_cell(
                            &mut current_row,
                            &mut seen_cols_in_row,
                            col,
                            String::new(),
                            limits,
                        )?;
                    } else {
                        let idx = current_row.len();
                        place_cell(
                            &mut current_row,
                            &mut seen_cols_in_row,
                            idx,
                            String::new(),
                            limits,
                        )?;
                    }
                }
            }
            Event::Text(e) => {
                if in_cell
                    && !in_formula
                    && ((in_v && cell_type != CellType::InlineStr)
                        || (in_is && in_is_t && rph_depth == 0))
                {
                    let raw: &str = e.as_ref();
                    let decoded = unescape_xml_text(raw)?;
                    let mut scratch_total = 0usize;
                    append_bounded_text(&mut cell_buf, &decoded, &mut scratch_total, limits)?;
                }
            }
            Event::CData(e) => {
                if in_cell
                    && !in_formula
                    && ((in_v && cell_type != CellType::InlineStr)
                        || (in_is && in_is_t && rph_depth == 0))
                {
                    let raw: &str = e.as_ref();
                    let mut scratch_total = 0usize;
                    append_bounded_text(&mut cell_buf, raw, &mut scratch_total, limits)?;
                }
            }
            Event::GeneralRef(e) => {
                if in_cell
                    && !in_formula
                    && ((in_v && cell_type != CellType::InlineStr)
                        || (in_is && in_is_t && rph_depth == 0))
                {
                    let raw: &str = e.as_ref();
                    let wrapped = format!("&{raw};");
                    let decoded = unescape_xml_text(&wrapped)?;
                    let mut scratch_total = 0usize;
                    append_bounded_text(&mut cell_buf, &decoded, &mut scratch_total, limits)?;
                }
            }
            Event::End(e) => {
                if depth == 0 {
                    return Err(PlyResultsError::invalid_xml(
                        "unmatched closing tag in worksheet XML",
                        "malformed_xml_nesting",
                    ));
                }
                depth -= 1;
                let qname = e.name();
                let name = local_name(qname.as_ref());
                if name == "row" && in_row {
                    if in_cell {
                        return Err(PlyResultsError::invalid_xml(
                            "row closed before cell element completed",
                            "malformed_xml_nesting",
                        ));
                    }
                    in_row = false;
                    current_row_num = None;
                    rows.push(std::mem::take(&mut current_row));
                } else if name == "c" && in_cell {
                    let resolved = resolve_cell_value(&cell_buf, cell_type, shared)?;
                    let trimmed = resolved.trim();
                    if trimmed.len() > limits.max_cell_bytes {
                        return Err(PlyResultsError::resource_limit(
                            format!(
                                "cell length {} exceeded max_cell_bytes {}",
                                trimmed.len(),
                                limits.max_cell_bytes
                            ),
                            "cell_size_limit",
                        ));
                    }
                    let next_total =
                        total_cell_bytes.checked_add(trimmed.len()).ok_or_else(|| {
                            PlyResultsError::resource_limit(
                                "total decoded cell bytes overflow",
                                "total_cell_bytes_limit",
                            )
                        })?;
                    if next_total > limits.max_total_cell_bytes {
                        return Err(PlyResultsError::resource_limit(
                            format!(
                                "total decoded cell bytes exceeded max_total_cell_bytes {}",
                                limits.max_total_cell_bytes
                            ),
                            "total_cell_bytes_limit",
                        ));
                    }
                    total_cell_bytes = next_total;

                    let idx = cell_col.unwrap_or(current_row.len());
                    place_cell(
                        &mut current_row,
                        &mut seen_cols_in_row,
                        idx,
                        trimmed.to_owned(),
                        limits,
                    )?;

                    in_cell = false;
                    cell_col = None;
                    in_v = false;
                    in_is = false;
                    in_is_t = false;
                    in_formula = false;
                    rph_depth = 0;
                    cell_buf.clear();
                } else if in_cell {
                    match name {
                        "f" => in_formula = false,
                        "v" => in_v = false,
                        "is" => {
                            in_is = false;
                            in_is_t = false;
                            rph_depth = 0;
                        }
                        "rPh" if rph_depth > 0 => rph_depth -= 1,
                        "t" => in_is_t = false,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    if !saw_root || !saw_sheet_data || depth != 0 || in_row || in_cell {
        return Err(PlyResultsError::invalid_xml(
            "truncated or structurally incomplete worksheet XML",
            "truncated_xml",
        ));
    }

    Ok(rows)
}

fn parse_row_attr_r(e: &BytesStart<'_>, max_rows: usize) -> Result<Option<u32>, PlyResultsError> {
    for attr in e.attributes() {
        let attr = attr.map_err(|err| {
            PlyResultsError::invalid_xml(format!("malformed row attribute: {err}"), "malformed_xml")
        })?;
        if local_name(attr.key.as_ref()) == "r" {
            let val: &str = attr.value.as_ref();
            let trimmed = val.trim();
            let rn = trimmed.parse::<u32>().map_err(|_| {
                PlyResultsError::invalid_xml(
                    format!("invalid row reference '{trimmed}'"),
                    "invalid_row_ref",
                )
            })?;
            if rn == 0 {
                return Err(PlyResultsError::invalid_xml(
                    "worksheet row reference must be >= 1",
                    "invalid_row_ref",
                ));
            }
            if (rn as usize) > max_rows.saturating_mul(4).max(100_000) {
                return Err(PlyResultsError::resource_limit(
                    format!("row reference {rn} is outside bounded worksheet range"),
                    "row_limit",
                ));
            }
            return Ok(Some(rn));
        }
    }
    Ok(None)
}

fn append_bounded_text(
    buf: &mut String,
    text: &str,
    total_bytes: &mut usize,
    limits: &ParseLimits,
) -> Result<(), PlyResultsError> {
    let next_len = buf
        .len()
        .checked_add(text.len())
        .ok_or_else(|| PlyResultsError::resource_limit("cell size overflow", "cell_size_limit"))?;
    if next_len > limits.max_cell_bytes {
        return Err(PlyResultsError::resource_limit(
            format!(
                "cell text size {} exceeded max_cell_bytes {}",
                next_len, limits.max_cell_bytes
            ),
            "cell_size_limit",
        ));
    }
    let next_total = total_bytes.checked_add(text.len()).ok_or_else(|| {
        PlyResultsError::resource_limit("total text bytes overflow", "total_cell_bytes_limit")
    })?;
    if next_total > limits.max_total_cell_bytes {
        return Err(PlyResultsError::resource_limit(
            format!(
                "total text bytes exceeded max_total_cell_bytes {}",
                limits.max_total_cell_bytes
            ),
            "total_cell_bytes_limit",
        ));
    }
    buf.push_str(text);
    *total_bytes = next_total;
    Ok(())
}

fn parse_cell_attrs(
    e: &BytesStart<'_>,
    limits: &ParseLimits,
) -> Result<(Option<(usize, u32)>, CellType), PlyResultsError> {
    let mut coord = None;
    let mut ctype = CellType::Default;
    for attr in e.attributes() {
        let attr = attr.map_err(|err| {
            PlyResultsError::invalid_xml(
                format!("malformed cell attribute: {err}"),
                "malformed_xml",
            )
        })?;
        let key = local_name(attr.key.as_ref());
        let val: &str = attr.value.as_ref();
        match key {
            "r" => {
                coord = Some(parse_cell_ref(val, limits.max_columns)?);
            }
            "t" => {
                let val = val.trim();
                ctype = if val.eq_ignore_ascii_case("s") {
                    CellType::SharedString
                } else if val.eq_ignore_ascii_case("inlinestr") {
                    CellType::InlineStr
                } else if val.eq_ignore_ascii_case("b") {
                    CellType::Bool
                } else if val.eq_ignore_ascii_case("str") {
                    CellType::FormulaStr
                } else if val.eq_ignore_ascii_case("e") {
                    CellType::Error
                } else {
                    CellType::Default
                };
            }
            _ => {}
        }
    }
    Ok((coord, ctype))
}

fn resolve_cell_value<'a>(
    raw: &'a str,
    ctype: CellType,
    shared: &'a [String],
) -> Result<&'a str, PlyResultsError> {
    match ctype {
        CellType::SharedString => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok("");
            }
            let idx = trimmed.parse::<usize>().map_err(|_| {
                PlyResultsError::invalid_xml(
                    format!("invalid shared string index '{trimmed}'"),
                    "invalid_shared_string_index",
                )
            })?;
            shared.get(idx).map(String::as_str).ok_or_else(|| {
                PlyResultsError::invalid_xml(
                    format!(
                        "shared string index {idx} out of bounds (table size {})",
                        shared.len()
                    ),
                    "invalid_shared_string_index",
                )
            })
        }
        CellType::Bool => match raw.trim() {
            "1" => Ok("TRUE"),
            "0" => Ok("FALSE"),
            other => Ok(other),
        },
        CellType::InlineStr | CellType::FormulaStr | CellType::Default | CellType::Error => Ok(raw),
    }
}

fn parse_cell_ref(reference: &str, max_columns: usize) -> Result<(usize, u32), PlyResultsError> {
    let trimmed = reference.trim();
    if trimmed.is_empty() {
        return Err(PlyResultsError::invalid_xml(
            "empty cell reference attribute",
            "invalid_cell_ref",
        ));
    }
    let mut value = 0usize;
    let mut letters = 0usize;
    let mut digits_start = None;
    for (offset, ch) in trimmed.bytes().enumerate() {
        if ch.is_ascii_alphabetic() && digits_start.is_none() {
            letters += 1;
            let digit = usize::from(ch.to_ascii_uppercase() - b'A') + 1;
            value = value
                .checked_mul(26)
                .and_then(|v| v.checked_add(digit))
                .ok_or_else(|| {
                    PlyResultsError::resource_limit(
                        format!("cell reference '{trimmed}' column index overflow"),
                        "column_limit",
                    )
                })?;
            if value > max_columns {
                return Err(PlyResultsError::resource_limit(
                    format!(
                        "cell reference '{trimmed}' column {value} exceeds max_columns {max_columns}"
                    ),
                    "column_limit",
                ));
            }
        } else if ch.is_ascii_digit() && letters > 0 {
            digits_start.get_or_insert(offset);
        } else {
            return Err(PlyResultsError::invalid_xml(
                format!("malformed cell reference '{trimmed}'"),
                "invalid_cell_ref",
            ));
        }
    }
    if letters == 0 || digits_start.is_none() {
        return Err(PlyResultsError::invalid_xml(
            format!("malformed cell reference '{trimmed}'"),
            "invalid_cell_ref",
        ));
    }
    let row_num = trimmed[digits_start.expect("checked above")..]
        .parse::<u32>()
        .map_err(|_| {
            PlyResultsError::invalid_xml(
                format!("cell reference '{trimmed}' row number overflow"),
                "invalid_cell_ref",
            )
        })?;
    if row_num == 0 {
        return Err(PlyResultsError::invalid_xml(
            format!("cell reference '{trimmed}' row must be >= 1"),
            "invalid_cell_ref",
        ));
    }
    Ok((value - 1, row_num))
}

// Default worksheet width is 256. Track it with four stack words;
// caller-selected larger widths use a sparse fallback without preallocation.
#[derive(Default)]
struct SeenColumns {
    small: [u64; 4],
    wide: HashSet<usize>,
}
impl SeenColumns {
    fn clear(&mut self) {
        self.small = [0; 4];
        self.wide.clear();
    }
    fn insert(&mut self, col: usize) -> bool {
        if col < 256 {
            let word = &mut self.small[col / 64];
            let bit = 1u64 << (col % 64);
            let is_new = *word & bit == 0;
            *word |= bit;
            is_new
        } else {
            self.wide.insert(col)
        }
    }
}

fn place_cell(
    row: &mut Vec<String>,
    seen_cols: &mut SeenColumns,
    col_idx: usize,
    value: String,
    limits: &ParseLimits,
) -> Result<(), PlyResultsError> {
    if col_idx >= limits.max_columns {
        return Err(PlyResultsError::resource_limit(
            format!(
                "column index {} exceeded max_columns {}",
                col_idx, limits.max_columns
            ),
            "column_limit",
        ));
    }
    if !seen_cols.insert(col_idx) {
        return Err(PlyResultsError::invalid_xml(
            format!("duplicate cell coordinate at column index {col_idx}"),
            "duplicate_cell",
        ));
    }
    if row.len() <= col_idx {
        row.resize(col_idx + 1, String::new());
    }
    row[col_idx] = value;
    Ok(())
}

#[cfg(test)]
mod optimized_path_tests {
    use super::*;

    #[test]
    fn reused_inflater_matches_fresh_members_including_errors() {
        let limits = ParseLimits::default();
        // Self-contained package test: independent valid, corrupt and stored
        // entries interleaved across repeated full resets. No fixture files
        // need to ship in the published crate for this check.
        let mut bytes = Vec::new();
        let mut entries = HashMap::new();
        for (name, raw, method, corrupt) in [
            (
                "large",
                (0..50_000).map(|i| (i * 31) as u8).collect::<Vec<u8>>(),
                8u16,
                false,
            ),
            ("tiny", b"independent tiny payload".to_vec(), 8, false),
            ("bad", b"corrupt compressed payload".to_vec(), 8, true),
            ("stored", b"stored bytes".to_vec(), 0, false),
        ] {
            let mut compressed = if method == 8 {
                miniz_oxide::deflate::compress_to_vec(&raw, 6)
            } else {
                raw.clone()
            };
            if corrupt {
                // Truncation is deliberately included in the declared member
                // so decoding, not an out-of-bounds ZIP offset, detects it.
                compressed.truncate(compressed.len() / 2);
            }
            let local_offset = bytes.len() as u32;
            let crc = crc32_ieee(&raw);
            bytes.extend_from_slice(&LFH_SIG.to_le_bytes());
            bytes.extend_from_slice(&20u16.to_le_bytes()); // version needed
            bytes.extend_from_slice(&0u16.to_le_bytes()); // flags
            bytes.extend_from_slice(&method.to_le_bytes());
            bytes.extend_from_slice(&0u32.to_le_bytes()); // time/date
            bytes.extend_from_slice(&crc.to_le_bytes());
            bytes.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&(name.len() as u16).to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes()); // extra
            bytes.extend_from_slice(name.as_bytes());
            bytes.extend_from_slice(&compressed);
            entries.insert(
                name.into(),
                ZipEntryMeta {
                    name: name.into(),
                    flags: 0,
                    method,
                    crc32: crc,
                    compressed_size: compressed.len() as u32,
                    uncompressed_size: raw.len() as u32,
                    local_header_offset: local_offset,
                },
            );
        }
        let archive = BoundedZipArchive {
            bytes: &bytes,
            entries,
        };
        let mut reused = None;
        for entry in ["large", "tiny", "bad", "stored", "large", "bad", "tiny"] {
            let mut fresh = None;
            let mut total_fresh = 0;
            let mut total_reused = 0;
            let expected = archive.read_entry(entry, &limits, &mut total_fresh, &mut fresh);
            let actual = archive.read_entry(entry, &limits, &mut total_reused, &mut reused);
            assert_eq!(expected.is_err(), entry == "bad", "{entry}");
            assert_eq!(actual, expected, "{entry}");
            assert_eq!(total_reused, total_fresh);
        }
        // Repository fixture sweep complements the self-contained package test.
        // Published crate intentionally omits the synthetic fixture corpus.
        let Ok(raw_manifest) = std::fs::read_to_string("fixtures/admitted/manifest.json") else {
            return;
        };
        let manifest: serde_json::Value = serde_json::from_str(&raw_manifest).unwrap();
        let mut checked = 0;
        for item in manifest["fixtures"].as_array().unwrap() {
            let name = item["name"].as_str().unwrap();
            let bytes = std::fs::read(format!("fixtures/admitted/{name}")).unwrap();
            let Ok(archive) = BoundedZipArchive::parse(&bytes, &limits) else {
                continue;
            };
            let mut reused = None;
            for entry in archive
                .entries
                .keys()
                .cycle()
                .take(archive.entries.len() * 2)
            {
                let mut fresh = None;
                let mut total_fresh = 0;
                let mut total_reused = 0;
                let expected = archive.read_entry(entry, &limits, &mut total_fresh, &mut fresh);
                let actual = archive.read_entry(entry, &limits, &mut total_reused, &mut reused);
                assert_eq!(actual, expected, "{name}, {entry}");
                assert_eq!(total_reused, total_fresh);
                checked += 1;
            }
        }
        assert!(checked > 100);
    }

    #[test]
    fn crc_matches_bitwise_reference_at_every_length_and_chunk_split() {
        let bytes: Vec<u8> = (0..129).map(|i| (i * 71) as u8).collect();
        for len in 0..=bytes.len() {
            let data = &bytes[..len];
            let mut oracle = u32::MAX;
            for &b in data {
                oracle ^= u32::from(b);
                for _ in 0..8 {
                    oracle = if oracle & 1 != 0 {
                        (oracle >> 1) ^ 0xedb8_8320
                    } else {
                        oracle >> 1
                    };
                }
            }
            assert_eq!(crc32_ieee(data), !oracle);
            for split in 0..=len {
                let state = crc32_update(u32::MAX, &data[..split]);
                assert_eq!(crc32_update(state, &data[split..]), oracle);
            }
        }
        assert_eq!(crc32_ieee(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn checked_columns_remain_exact_at_bitmap_and_wide_boundary() {
        let mut seen = SeenColumns::default();
        for col in [0, 63, 64, 127, 128, 191, 192, 255, 256, 4096] {
            assert!(seen.insert(col));
            assert!(!seen.insert(col));
        }
        seen.clear();
        for col in [0, 255, 256, 4096] {
            assert!(seen.insert(col));
        }
        let limits = ParseLimits {
            max_columns: 300,
            ..ParseLimits::default()
        };
        let sheet = "<worksheet><sheetData><row r='1'><c r='IV1'><v>1</v></c><c r='IW1'><v>2</v></c></row></sheetData></worksheet>";
        let rows = parse_worksheet_xml(sheet, &[], &limits).unwrap();
        assert_eq!(rows[0][255], "1");
        assert_eq!(rows[0][256], "2");
        let bad = sheet.replace("r='IV1'", "r='IW1'");
        assert!(parse_worksheet_xml(&bad, &[], &limits).is_err());
    }

    #[test]
    fn borrowed_cell_values_still_enforce_limits_and_entity_rules() {
        assert!(matches!(
            unescape_xml_text("literal").unwrap(),
            Cow::Borrowed("literal")
        ));
        assert_eq!(unescape_xml_text("A&amp;B").unwrap(), "A&B");
        assert!(unescape_xml_text("&not_admitted;").is_err());
        assert!(parse_cell_ref("A1x", 256).is_err());
        assert_eq!(parse_cell_ref("a000001", 256).unwrap(), (0, 1));
        let limits = ParseLimits {
            max_cell_bytes: 3,
            ..ParseLimits::default()
        };
        let xml = "<worksheet><sheetData><row r='1'><c r='A1' t='s'><v>0</v></c></row></sheetData></worksheet>";
        assert!(parse_worksheet_xml(xml, &["abcd".to_owned()], &limits).is_err());
    }
}
