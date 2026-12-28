## ADDED Requirements

### Requirement: Documented broadcast inputs

The library SHALL parse only admitted documented Lichess broadcast snapshots into typed source-scoped metadata, rounds, players/teams and available standings, without network I/O.

#### Scenario: Documented broadcast inputs contract
- **WHEN** A caller supplies a valid tournament/round snapshot
- **THEN** The parser emits stable event/round identities and published facts and marks absent values unknown.

### Requirement: Coverage and provenance

The library SHALL distinguish published facts from derived results and incomplete broadcast coverage, without converting missing games into losses or wins.

#### Scenario: Coverage and provenance contract
- **WHEN** Only some scheduled boards are broadcast
- **THEN** The output reports known coverage and does not claim official complete standings.

### Requirement: Bounded equivalent parsing

The library SHALL enforce progressive limits and deterministic errors on malformed or oversized input with equivalent Rust and WASM results.

#### Scenario: Bounded equivalent parsing contract
- **WHEN** A snapshot exceeds configured limits or repeats conflicting stable IDs
- **THEN** Native and WASM reject with the same structured error before unbounded allocation.
