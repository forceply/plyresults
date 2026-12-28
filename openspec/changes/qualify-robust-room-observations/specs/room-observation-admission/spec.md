## ADDED Requirements

### Requirement: Explicit partial room observation admission
The experimental room adapter SHALL retain its strict mode as default and may expose separately qualified opt-in partial admission preserving independently known facts, diagnostic scope and unresolved observations under bounded memory. It MUST NOT silently merge ambiguous identities, score conflicting facts or promote a partial ranking to official.

#### Scenario: Conflicting occurrence
- **WHEN** an opt-in partial observation includes conflicting duplicate games, ambiguous round references or a self-pairing
- **THEN** the unresolved occurrences are retained as bounded source observations with explicit diagnostics and are not falsely scored; derived coverage and ranking authority remain partial and provisional.

#### Scenario: Strict caller or resource violation
- **WHEN** a strict caller receives conflicting input, or any caller exceeds resource limits
- **THEN** the existing strict error or resource hard error is returned; no arbitrary partial success.

### Requirement: Faithful score, ordering and display projection
The room adapter SHALL distinguish published number, optional derived display seed, observed board score and completed team match points and preserve source round ordering, labels, identities, lexical score and correct board color.

#### Scenario: Incomplete team match, missing seed
- **WHEN** a team match lacks completion evidence and a participant has no published seed
- **THEN** board score and observed results may be represented, completed match points and published seed remain missing, and any derived display order is separate and provisional.

### Requirement: Measured typed input efficiency
Additive native and WASM APIs SHALL preserve single-core exact semantic behavior and bounded allocation, and any optimization MUST be supported by paired equivalent-output timing and allocation measurements inclusive of caller projection.

#### Scenario: Admission qualification
- **WHEN** a candidate room observation API is qualified
- **THEN** independent strict and partial fixture outcomes, resource bounds, canonical native/WASM parity, representative cold/warm performance and retained official XLSX gates are documented; Experimental provider status remains until separately verified real-provider evidence.
