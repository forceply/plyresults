## ADDED Requirements

### Requirement: Stable bounded identity admission
The parser SHALL admit genuine linked source identifiers without inventing usernames or joining by display name. Strict mode SHALL reject contradictory identity components; safe partial mode SHALL account for each accepted, coalesced or quarantined occurrence and withhold affected derived results. Canonical views SHALL preserve stable participant and game identities.

#### Scenario: Identical names and distinct provider IDs
- **WHEN** two participants have identical display names but distinct valid source IDs
- **THEN** roster, standings and pairing sides remain distinguishable by typed source identity.

#### Scenario: Conflicting source claims
- **WHEN** game identity claims form a contradictory component
- **THEN** strict mode reports the error, and partial mode excludes the affected occurrences without silently merging players or losing unrelated valid games.

### Requirement: Conservative scoring and ranking
The parser SHALL withhold score for explicitly unfinished observations, preserve explicit scored byes without counting them as played wins, and distinguish forfeits. It SHALL distinguish observed team-board scores from completed-match points, require evidence of completion, and omit unsupported canonical standings. It SHALL NOT claim official ranking or live transport support.

#### Scenario: Unfinished result token
- **WHEN** a live or otherwise unfinished observation includes a final-looking result or forfeit
- **THEN** its score is withheld and the conflict is diagnosed.

#### Scenario: Global board numbering without match completion evidence
- **WHEN** a team observation uses global board numbers and lacks expected board count or completed-round evidence
- **THEN** observed board point sums and team-pair groups are available, but unknown match points and ranks are withheld.

### Requirement: Reproducible qualification without private-data disclosure
Public CI SHALL verify all checksum-bound anonymous fixture contracts and deterministic scale workloads across native, Node and browser bindings. Actual provider verification SHALL be explicitly file-only and compare independently calculated counts and scores, with aggregate receipts only.

#### Scenario: Authorized local capture verification
- **WHEN** an authorized exact capture is supplied to the manual verifier
- **THEN** its SHA-256, non-identifying conservation and score checks are recorded without transmitting or printing raw provider data.


### Requirement: Scoped capability admission
The library SHALL expose typed room-format and capability evidence independent of provider-wide support and source authority. Verified caller-supplied observation parsing SHALL NOT imply official ranking, complete coverage or live transport.

#### Scenario: Capability query
- **WHEN** a consumer queries scoped room capabilities
- **THEN** it can distinguish verified individual Swiss observation/points and qualified team observation/attested match-point scope from experimental ordering and unsupported official ranking/live transport, with identical native and WASM metadata.
