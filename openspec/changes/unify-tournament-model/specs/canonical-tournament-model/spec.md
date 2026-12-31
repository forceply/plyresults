## ADDED Requirements

### Requirement: Shared typed tournament facts
PlyResults SHALL expose one versioned provider-neutral Rust/WASM/TypeScript model for participants, rounds, individual games, team matches, standings, ordered tie-break descriptors, schedule and player history without discarding the source semantics of legacy tables.

#### Scenario: Two provider views
- **WHEN** a supported official XLSX and an experimental caller-supplied room are projected
- **THEN** both use the identical canonical view/participant/game types, and provider qualification and authority remain separate metadata.

#### Scenario: Preserve complete legacy output
- **WHEN** a caller opts into provider details
- **THEN** the exact legacy parsed table and relevant source details are recoverable without reparsing; default lean output has equal canonical facts and explicit omitted-details notice.

### Requirement: Provenance and source coverage
Support level SHALL be orthogonal to authority and completeness. Officially supported denotes qualified documented provider export; unofficially supported denotes qualified unofficial input contract within its scope; experimental denotes limited qualification or absence of a parser. Input contract and parser evidence SHALL be independent metadata. None implies endorsement, acquisition authorization, transport or every value's finality.

#### Scenario: Unverified room
- **WHEN** caller-supplied Chess.com room data is decoded
- **THEN** all derived table views are provisional even when declared complete, observed provider IDs are available through explicit observation opt-in without duplicating derived views by default, no live provider endpoint or official ranking is claimed.

#### Scenario: Revision and identity
- **WHEN** two observations share a display name or different revisions
- **THEN** no identity merge occurs solely by display name, source scope and revision remain separate, and a missing identity stays missing.

### Requirement: Exact uncertainty and ordering
Canonical facts SHALL distinguish missing, unknown, not applicable and explicit value; score lexical text and exact decimal precision, rank ties, unknown columns, source round order/labels, team score types, games without results, byes/forfeits, missing board numbers and source times SHALL remain faithful.

#### Scenario: Zero and incomplete games
- **WHEN** a zero rating/score, a missing value, and an unplayed or forfeited game appear
- **THEN** they remain distinct, no played result is inferred, and nonnumeric/unsupported result text is preserved.

#### Scenario: Future nonnumeric round and high-precision score
- **WHEN** a synthetic model fact has a nonnumeric round identifier, a source offset timestamp and decimal exceeding JS integer precision
- **THEN** source ordering, timestamp and exact coefficient/scale round-trip without narrowing, and no future provider support is claimed.

### Requirement: Bounded additive native and WASM APIs
Canonical projection SHALL reuse existing parser/derivation, consume/reuse owned strings when feasible, avoid mandatory legacy duplication, and preserve unchanged legacy performance paths.

#### Scenario: Invalid or oversized input
- **WHEN** context, workbook or experimental room violates configured bounds or supplies an unsafe JS numeric field
- **THEN** return the same structured native/WASM error without unbounded projection or data coercion.

#### Scenario: Qualification
- **WHEN** the candidate is qualified
- **THEN** representative authorized real XLSX and original synthetic fixture outcomes, native/Node/Web canonical and legacy parity, same-input allocation/timing receipts, platform/MSRV/spec and clean-package rehearsals are recorded; no publication or consumer migration follows without owner authorization.

#### Scenario: Lean wire and selected view
- **WHEN** an application requests room standings only, or a scalar source fact is missing
- **THEN** unrequested pairing/roster/schedule and duplicate observation materialization is avoided, selected standings equal the full projection, omitted scalar facts deserialize exactly as Missing, and every explicit Unknown/NotApplicable/Value remains in the wire representation.
