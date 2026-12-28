# ADR-002: Pure bounded parsing and provider boundaries

Status: Implemented for 0.1.0 release candidate (awaiting explicit owner publication sign-off).

The core decodes caller-supplied bytes (`&[u8]` / `Uint8Array`) and interprets typed tournament tables with zero network, filesystem, cache, UI, persistence, authentication, or implicit clock dependencies. Optional network-free helpers (`parse_chess_results_url`, `build_chess_results_export_url`, `is_allowed_chess_results_host`, `classify_export_response`) validate allowlisted domains, numeric `tnr`/`art`/`rd` parameters, and HTML `not_published` export bodies without performing any HTTP I/O.

Untrusted `.xlsx` processing (`src/xlsx.rs`) implements a pure-safe-Rust streaming ZIP + `miniz_oxide` DEFLATE + IEEE CRC-32 + `quick-xml` pipeline enforcing progressive `ParseLimits` ceilings before allocation: compressed size, entry count, per-entry and aggregate actual decompressed bytes, compression ratio, path traversal, duplicate entries, encryption, CRC/header consistency, forbidden `<!DOCTYPE>`/DTD, UTF-16 rejection, XML depth/events, shared-string count, row/column/sparse-index (`XFD1`) limits, and cell byte budgets.
