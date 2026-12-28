//! Typed error model shared verbatim by native Rust and WASM/TypeScript APIs.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Machine-readable error classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Export response indicates the tournament or table is not published yet
    /// (for example, an HTML "Record not found" page or empty export body).
    NotPublished,
    /// Input is a recognized format outside the supported OOXML `.xlsx` scope
    /// (for example legacy binary `.xls`, `.xlsb`, encrypted ZIP, unsupported
    /// compression method, chartsheet-only workbook, or non-UTF-8 XML).
    UnsupportedFormat,
    /// Valid spreadsheet decoded, but the table layout is unrecognized or
    /// genuinely ambiguous and cannot be interpreted without guessing.
    ShapeChanged,
    /// Corrupt, truncated, inconsistent, or unsafe ZIP archive structure
    /// (bad headers, CRC-32 mismatch, size mismatch, duplicate entry names,
    /// path traversal, or missing required workbook parts).
    InvalidArchive,
    /// Malformed XML, forbidden DTD/DOCTYPE declaration, invalid UTF-8,
    /// out-of-range shared string index, or malformed cell reference.
    InvalidXml,
    /// Progressive resource bound exceeded before allocation (archive size,
    /// entry count, decompressed bytes, compression ratio, XML depth/events,
    /// row/column/cell limits, or aggregate memory budget).
    ResourceLimit,
    /// Invalid caller-provided parameters (for example invalid limits or
    /// disallowed provider URL/identifier).
    InvalidInput,
}

impl ErrorCode {
    /// Canonical snake_case string identifier for this error code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotPublished => "not_published",
            Self::UnsupportedFormat => "unsupported_format",
            Self::ShapeChanged => "shape_changed",
            Self::InvalidArchive => "invalid_archive",
            Self::InvalidXml => "invalid_xml",
            Self::ResourceLimit => "resource_limit",
            Self::InvalidInput => "invalid_input",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Structured, deterministic error returned by all PlyResults operations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlyResultsError {
    /// Machine-readable error category.
    pub code: ErrorCode,
    /// Human-readable description of what failed.
    pub message: String,
    /// Optional stable sub-code or diagnostic key (for example `zip_ratio_limit`).
    pub detail: Option<String>,
}

impl PlyResultsError {
    /// Create a new error without a sub-detail tag.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            detail: None,
        }
    }

    /// Create a new error with a machine-readable diagnostic detail key.
    #[must_use]
    pub fn with_detail(
        code: ErrorCode,
        message: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            detail: Some(detail.into()),
        }
    }

    /// Shorthand for [`ErrorCode::NotPublished`].
    #[must_use]
    pub fn not_published(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::NotPublished, message, detail)
    }

    /// Shorthand for [`ErrorCode::UnsupportedFormat`].
    #[must_use]
    pub fn unsupported_format(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::UnsupportedFormat, message, detail)
    }

    /// Shorthand for [`ErrorCode::ShapeChanged`].
    #[must_use]
    pub fn shape_changed(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::ShapeChanged, message, detail)
    }

    /// Shorthand for [`ErrorCode::InvalidArchive`].
    #[must_use]
    pub fn invalid_archive(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::InvalidArchive, message, detail)
    }

    /// Shorthand for [`ErrorCode::InvalidXml`].
    #[must_use]
    pub fn invalid_xml(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::InvalidXml, message, detail)
    }

    /// Shorthand for [`ErrorCode::ResourceLimit`].
    #[must_use]
    pub fn resource_limit(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::ResourceLimit, message, detail)
    }

    /// Shorthand for [`ErrorCode::InvalidInput`].
    #[must_use]
    pub fn invalid_input(message: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::with_detail(ErrorCode::InvalidInput, message, detail)
    }
}

impl fmt::Display for PlyResultsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.detail {
            Some(detail) => write!(f, "{} ({}): {}", self.code, detail, self.message),
            None => write!(f, "{}: {}", self.code, self.message),
        }
    }
}

impl std::error::Error for PlyResultsError {}
