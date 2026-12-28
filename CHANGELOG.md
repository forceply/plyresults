# Changelog

All notable changes to PlyResults are documented in this file.

## 0.2.0 (unreleased)

- Add native and Node/Web WASM Chess.com room derivation, with lean standings+pairings or full supplemental starting list/schedule output from one core.
- Computed standings are always provisional, with explicit source scope, assumptions, typed missing/bye/forfeit/unplayed semantics and match completion checks; no network, moves, auth or live-stream logic.
- Preserve stable identity and round membership, correct alternating team board colors and retain unresolved boards without inventing scores; reject conflicting duplicate game IDs.
- Optimize XLSX decoding and semantic parsing, with equal-grid Calamine and previous-release evidence and unchanged full DTO output on 25 authorized real official exports.
- Actual Chess.com room capture validation, independent final qualification and separate owner release approval remain open.

## [0.1.0] - 2026-12-28 (Rust and npm published separately)

### Added
- **Pure, bounded Rust OOXML `.xlsx` decoder (`src/xlsx.rs`, `src/limits.rs`):** `#![forbid(unsafe_code)]`, streaming ZIP + `miniz_oxide` DEFLATE + IEEE CRC-32 + `quick-xml` parser with progressive pre-allocation `ParseLimits` (compressed size, entry count, per-entry and aggregate decompressed bytes, compression ratio, path traversal, duplicate entries, CRC/header consistency, forbidden `<!DOCTYPE>`/DTD, XML depth/events, row/column/sparse-index, and cell-size ceilings).
- **Semantic tournament parser & versioned DTOs (`src/parser.rs`, `src/types.rs`, `src/error.rs`):**
  - Team and individual standings (`StandingsTable`), starting rank lists (`StartingListTable`), team pairings (`art=2`, `PairingsTable`), team board-by-board pairings (`art=3`, `PairingsTable`), individual pairings (`IndividualPairingsTable`), round schedules (`art=14`, `RoundScheduleTable`), player history (`art=9`, `PlayerHistoryTable`), and automatic table classification (`parse_xlsx_auto`).
  - Multilingual and reordered headers, annotated tie-break promotion (`Tie BreakN:` / `WertungN:`), shared-rank forward-fill with `rank_shared`, unknown column preservation, distinct missing (`None`) vs explicit zero (`Some("0")`) vs `PairingStatus` (`played`, `unplayed`, `bye`, `forfeit`), and validated team-to-board merging (`merge_pairings_with_boards` returning `MergeReport` without guessing ambiguous matches).
  - Pure derived schedule builders (`derive_round_schedule_from_pairings`, `derive_team_schedule`, `derive_player_schedule_from_team_pairings`, `derive_player_schedule_from_individual_pairings`).
- **Optional network-free provider helpers (`src/provider.rs`):** Allowlisted Chess-results URL validation (`parse_chess_results_url`, `build_chess_results_export_url`, `is_allowed_chess_results_host`) and `NotPublished` export classification (`classify_export_response`).
- **Generated WebAssembly / TypeScript package (`wasm` feature, `pkg/`):** Single Rust core compiled to `wasm32-unknown-unknown` with `wasm-bindgen 0.2.131`, dual Node (`plyresults`) and browser/edge (`plyresults/web`) ESM entrypoints, strict `index.d.ts` declarations, and exact output/error parity with native Rust.
- **Qualification & documentation:** 26 admitted synthetic + adversarial fixtures (`fixtures/admitted/manifest.json`), 58-check Native==Node==Web parity suite, external Rust/npm/Next.js 15 server-only consumer verification, paired benchmarks (`docs/PROVENANCE_AND_COMPARISONS.md`), and coverage matrix (`docs/COVERAGE_MATRIX.md`).

### Fixed during final qualification
- Recognize German and Spanish tournament labels, bilingual team columns, shifted board-pairing layouts, prefixed color/results, and distinguish FIDE ID from unrelated provider ID.
- Preserve distinct rating columns using stable unique keys.
