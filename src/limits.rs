//! Progressive resource bounds enforced before allocation during ZIP and XML decoding.

use crate::error::PlyResultsError;
use serde::{Deserialize, Serialize};

/// Progressive bounds applied while reading untrusted `.xlsx` archives.
///
/// Every bound is enforced *before* or *during* incremental decoding rather than
/// after full decompression or allocation. Defaults are sized to handle large
/// Olympiad spreadsheets while defeating decompression bombs and sparse-grid
/// memory exhaustion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParseLimits {
    /// Maximum compressed input archive size in bytes (default: 16 MiB).
    pub max_input_bytes: usize,
    /// Maximum number of ZIP central-directory entries (default: 1,024).
    pub max_zip_entries: usize,
    /// Maximum actual decompressed bytes for any single selected XML entry (default: 16 MiB).
    pub max_entry_uncompressed_bytes: usize,
    /// Maximum aggregate actual decompressed bytes across all read entries (default: 32 MiB).
    pub max_total_uncompressed_bytes: usize,
    /// Maximum allowed decompressed-to-compressed ratio once an entry exceeds 64 KiB
    /// of decompressed output (default: 100x).
    pub max_compression_ratio: u32,
    /// Maximum number of `<si>` entries in `sharedStrings.xml` (default: 200,000).
    pub max_shared_strings: usize,
    /// Maximum XML element nesting depth (default: 64).
    pub max_xml_depth: usize,
    /// Maximum streaming XML events per XML entry (default: 2,000,000).
    pub max_xml_events: usize,
    /// Maximum parsed worksheet rows (default: 25,000).
    pub max_rows: usize,
    /// Maximum column count and 0-based sparse column index ceiling (default: 256).
    pub max_columns: usize,
    /// Maximum UTF-8 byte length of a single decoded cell or shared string (default: 64 KiB).
    pub max_cell_bytes: usize,
    /// Maximum aggregate UTF-8 bytes stored across shared strings or decoded cells (default: 32 MiB).
    pub max_total_cell_bytes: usize,
}

impl Default for ParseLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,
            max_zip_entries: 1_024,
            max_entry_uncompressed_bytes: 16 * 1024 * 1024,
            max_total_uncompressed_bytes: 32 * 1024 * 1024,
            max_compression_ratio: 100,
            max_shared_strings: 200_000,
            max_xml_depth: 64,
            max_xml_events: 2_000_000,
            max_rows: 25_000,
            max_columns: 256,
            max_cell_bytes: 64 * 1024,
            max_total_cell_bytes: 32 * 1024 * 1024,
        }
    }
}

impl ParseLimits {
    /// Validate that all configured limits are positive and internally consistent.
    pub fn validate(&self) -> Result<(), PlyResultsError> {
        if self.max_input_bytes == 0
            || self.max_zip_entries == 0
            || self.max_entry_uncompressed_bytes == 0
            || self.max_total_uncompressed_bytes == 0
            || self.max_compression_ratio == 0
            || self.max_shared_strings == 0
            || self.max_xml_depth == 0
            || self.max_xml_events == 0
            || self.max_rows == 0
            || self.max_columns == 0
            || self.max_cell_bytes == 0
            || self.max_total_cell_bytes == 0
        {
            return Err(PlyResultsError::invalid_input(
                "all ParseLimits fields must be greater than zero",
                "zero_limit",
            ));
        }
        if self.max_total_uncompressed_bytes < self.max_entry_uncompressed_bytes {
            return Err(PlyResultsError::invalid_input(
                "max_total_uncompressed_bytes must be >= max_entry_uncompressed_bytes",
                "inconsistent_limits",
            ));
        }
        Ok(())
    }
}
