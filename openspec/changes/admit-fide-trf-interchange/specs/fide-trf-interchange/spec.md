## ADDED Requirements

### Requirement: Versioned report parsing

The library SHALL admit supported TRF06, TRF16 and TRF26 inputs against explicit official record contracts with typed metadata, participants, results and available team facts.

#### Scenario: Versioned report parsing contract
- **WHEN** An admitted report uses a supported version
- **THEN** All supported facts are recovered deterministically and unknown record types are reported without invented semantics.

### Requirement: Faithful pairing and standings facts

The library SHALL preserve report source facts and explicit missing, unplayed, bye and forfeit states without guessing unavailable board numbers, times, ranking or pairings.

#### Scenario: Faithful pairing and standings facts contract
- **WHEN** A report contains a forfeit and no published board number
- **THEN** The output preserves the forfeit and leaves the board number absent.

### Requirement: Bounded local interchange

The library SHALL parse bounded local bytes in Rust and generated WASM without transport or pairing-engine dependencies.

#### Scenario: Bounded local interchange contract
- **WHEN** A malformed oversized record, contradictory pairing or unknown version is supplied
- **THEN** The parser reports structured error or documented unsupported diagnostics and does not fabricate a tournament.
