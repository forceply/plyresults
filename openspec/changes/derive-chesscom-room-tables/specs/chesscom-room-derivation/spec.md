## ADDED Requirements

### Requirement: Bounded pure room projection
The library SHALL accept caller-provided typed room or JSON bytes within explicit resource limits and SHALL NOT perform provider retrieval, auth, cache, live stream, move or PGN operations.

#### Scenario: Oversize or invalid input
- **WHEN** JSON bytes, games, players, rounds or projected string budgets exceed limits or the projection is malformed
- **THEN** it returns a typed resource-limit or invalid-input error before semantic processing

### Requirement: Non-authoritative deterministic tables
The library SHALL expose typed individual/team standings, starting list, match/pairings and board-level data with round schedule and explicit room-derived provenance. It SHALL preserve missing facts and report unknown or ambiguous identity, score or round rather than silently merging or inventing official positions.

#### Scenario: Partial room or uncertain rules
- **WHEN** the supplied room has unfinished, unknown, ambiguous or omitted results or scoring information
- **THEN** derived scores, statuses, warnings and provisional order are distinguished from official results; unfinished matches do not acquire final match points

#### Scenario: Unambiguous game facts
- **WHEN** the room identifies two players, their colors and a recognized result
- **THEN** typed pairing and observed standings incorporate that result exactly once

### Requirement: Single shared semantic core and qualification
Native Rust and generated WASM interfaces SHALL return the same normalized DTOs, errors and diagnostics. Qualification SHALL include synthetic cases and local lawful provider captures without publicly redistributing third-party data, and documented comparison to previous host behavior.

#### Scenario: Cross-runtime data
- **WHEN** identical admitted fixture bytes and limits are supplied to native, Node and Web WASM
- **THEN** normalized output and error status agree exactly
