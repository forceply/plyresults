# Changelog

All notable changes to PlyResults are documented in this file.

## [0.4.0] — unreleased candidate

- Add a bounded, pure metadata classifier for explicit Chess.com catalogue index/room and unknown shapes, preserving source identity, raw dates and child-room references without creating playable rounds or inferring complete membership.
- Classify explicit team, individual, unknown and conflicting competition evidence independently of ranking support; preserve pre-start structure without games, and keep existing room projections and provider support labels unchanged.
- Add generated Node/Web and TypeScript entrypoints, synthetic native/WASM/browser qualification cases and a bounded structural performance harness. This candidate has no live transport or raw actual index certification; see [scope](docs/qualification/plyresults-040-catalogue/RELEASE-SCOPE.md).

## [0.3.0] - 2026-12-31

- Admit bounded Chess.com Events room envelopes with genuine numeric/FIDE/user identities, stable IDs in canonical roster and pairings, scored byes, explicit unfinished-state precedence, and forfeits.
- Support verified caller-supplied individual Swiss observations and standard points, match/knockout observations without official placement, and actual team board grouping/observed scores. Match points require attested complete scored boards; official rankings and live transport are not provided.
- Add `chesscom_room_capabilities()` / `chesscomRoomCapabilities()`, distinguishing scoped parser evidence from the independent provider admission tier and unsupported official ranking/transport.
- Withhold canonical standings and ranks for unknown, conflicting, nonranking or unsupported scoring formats; omit team ranking when completed match points are unknown. Partial mode quarantines inconsistent identity components, strict mode rejects.
- Distinguish explicit Chess-results not-paired rows (`unpaired`) and missing opponent facts (`unknown`) from a real bye; preserve raw source label and result without inventing a game outcome. Accept the validated legacy tournament URL form `/tnrWZ.aspx?tno=<digits>`.
- Recognize Chess.com recorded non-played decisive defaults and awarded draws without counting played wins; normalize blank optional titles. Authoritatively corroborated actual organizer results.
- Add three provider admission tiers (officially supported, unofficially supported, experimental), independent input contract and parser evidence. Canonical snapshot wire schema 2 updates support metadata while retaining authority, coverage and all scoped capability/error behavior. Legacy Rust metadata reads conservatively; host transport remains unsupported.
- Reduce bounded XLSX parsing allocation by moving retained decoded standings cells and reusing a fully reset inflater within one workbook; borrowed-grid APIs, exact DTOs and all resource/error checks remain unchanged.
- Normalize confidently recognized provider time-control labels into typed clock periods with compact display, returning explicit unknown for ambiguous/unsupported/overflow cases. Native and Node/Web standalone helpers share canonical projection logic; legacy raw metadata remains intact.
- Source compatibility: expanded public Rust room and pairing structs and enums require consumers to update explicit struct literals/exhaustive matches. Existing completed Chess-results game semantics are unchanged.
- Twelve original actual local observations (16,618 game occurrences), plus 35 additional observations (9,029 game occurrences; possible overlap), checksum-bound anonymous fixtures, generated room workloads, native/Node/Web parity and hosted qualification; no private provider data redistributed. See [release scope](docs/qualification/plyresults-030/RELEASE-SCOPE.md).

## [0.2.1] - 2026-12-29

- Add opt-in partial observation admission for the existing experimental Chess.com room adapter, retaining every original typed occurrence and explicit accepted, coalesced and quarantined counts. Strict behavior and verified Chess-results APIs are unchanged.
- Preserve unambiguous games when other observations have conflicting duplicate IDs, ambiguous round links, self-pairings, same-team boards or contradictory affiliation. No inferred official rank; final team match points withheld in affected rounds or when origin is unknown.
- Add explicitly caller-attested round-local game-ID scope; default remains room-global. Distinct uniquely resolved declared rounds can disambiguate a repeated ID only when the caller warrants that scope.
- Use independent roster/current-game affiliation for partial derivation to avoid propagating metadata from excluded occurrences. Maintain source lexical results/board colors, structured diagnostics and hard resource/identity-graph errors.
- Add generated Rust-backed Node/Web and TypeScript partial observation API. Chess.com remains Experimental; no live provider integration or official ranking claim.

## [0.2.0] - 2026-12-29

- Optimize bounded OOXML decoding and semantic parsing while preserving typed Chess-results output and errors.
- Qualify a WASM-only speed-optimized profile and reproducible diagnostic path remapping; native release settings are unchanged.
- Qualify equal-grid comparisons with Calamine/ExcelJS, native/Node/Web parity and official-export equivalence; see `docs/qualification/plyresults-020/RECEIPT.md` for measurements and limitations.
- Accept genuine ArrayBuffers across browser/Node realms without trusting spoofed brands; preserve existing supported binary views.
- Accept real Chess-results export language selector `lan=0` without weakening URL validation; verified on two authorized XLSX/HTML capture pairs.
- Add provider-neutral canonical tournament snapshots and exact score/identity/provenance model with optional lossless original parsed details, Rust and generated WASM/TypeScript. Existing table APIs and parser hot paths remain unchanged.
- Add explicitly experimental caller-supplied Chess.com room JSON projection through the existing bounded semantic core; synthetic qualification only. No live provider fetching or official ranking claim. Lichess, FIDE TRF and Swiss-Manager remain planned.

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
