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

#### Scenario: Aborted or conflicting lifecycle
- **WHEN** the status or termination explicitly identifies an aborted game, including a conflicting bye marker or scored result
- **THEN** the canonical state is cancelled, no points or played outcome are awarded, and contradictory evidence is diagnosed without discarding the original observations.

#### Scenario: Conflicting double-forfeit and bye
- **WHEN** explicit double-forfeit evidence appears with a bye marker or incompatible positive result
- **THEN** a positive bye award is never generated; compatible zero-point scores may be retained, and contradictions are diagnosed.

#### Scenario: Unknown and suspended lifecycle
- **WHEN** a nonblank explicit game lifecycle is unknown, or suspended or paused, even with a final-looking result
- **THEN** no points are awarded; the unknown state is explicitly diagnosed, and suspended or paused is not a completed game.

#### Scenario: ID-only allocated bye
- **WHEN** either side of an allocated bye is a genuine participant identified by a stable provider ID, username or positive FIDE ID but no display name
- **THEN** observed and derived views retain that participant and do not fabricate an opponent or erase its identity.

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

### Requirement: Preserve unpaired source semantics
The library SHALL distinguish explicit unpaired source labels from allocated byes and unknown missing opponents. It SHALL preserve the raw source label and lexical result without implying a completed game or outcome.

#### Scenario: Published unpaired placeholder
- **WHEN** a paired-table row contains an explicit not-paired label and lexical zero with no opponent
- **THEN** the row is unpaired with non-applicable opponent/outcome, retaining raw evidence without a played or bye score.

### Requirement: Preserve scored non-played source semantics
A recorded non-played decisive/default or awarded drawn score SHALL conserve recognized points but SHALL NOT count a played win; explicit unfinished lifecycle takes precedence.

#### Scenario: A verified scored non-played result
- **WHEN** a recognized provider non-played termination accompanies a recorded result and no explicit unfinished lifecycle conflicts
- **THEN** points are preserved as a non-played award, not a played win; unrecognized or absent scores remain unscored.

### Requirement: Normalize missing optional title facts
Blank optional title strings SHALL not become known title facts.

#### Scenario: Blank provider title
- **WHEN** a source title is empty or contains only whitespace
- **THEN** the optional title remains missing unless an explicit nonblank source title is available.

### Requirement: Validate legacy tournament references
Exact legacy tournament links SHALL normalize through the same validated source reference boundary without allowing unrelated paths or ambiguous identities.

#### Scenario: Legacy tournament link admission
- **WHEN** an admitted provider link supplies one valid legacy tournament identifier
- **THEN** the canonical reference is returned; unrelated paths and ambiguous identifiers are rejected.

### Requirement: Three-tier provider support metadata
The library SHALL expose officially supported, unofficially supported and experimental admission tiers independently of the input contract, parser evidence, fact authority, coverage and scoped capabilities.

#### Scenario: Qualified and unimplemented provider parsers
- **WHEN** a caller queries provider support
- **THEN** qualified Chess-results documented exports are officially supported, the scoped caller-supplied Chess.com envelope parser is unofficially supported, and future unimplemented parsers are experimental with explicit not-implemented evidence. No fetch is supported.

#### Scenario: Canonical source metadata
- **WHEN** canonical views are projected from either input contract
- **THEN** wire schema 2 records the input contract and current tier without changing source authority or completeness. Older experimental metadata is not promoted by deserialization; omitted evidence is unknown or unspecified.

#### Scenario: Scoped capability and error preservation
- **WHEN** a caller supplies unsupported, conflicting or incomplete room observations
- **THEN** tier metadata does not change admission, quarantine, limits, scoring or ranking evidence and does not claim provider endorsement, official placement or acquisition authorization.

### Requirement: Provider-specific normalized time controls
Canonical views SHALL retain the original raw clock label and include optional typed clock periods only for confidently recognized provider formats. The same bounded single-core operation SHALL be independently callable without acquiring or parsing a tournament.

#### Scenario: PGN-style provider seconds
- **WHEN** a caller supplies Chess.com clock labels of 180, 180+2 or explicit move-count periods
- **THEN** exact checked initial seconds, increment and move counts are returned with a compact display label; omitted and explicit zero increment values remain distinguishable where source semantics allow it.

#### Scenario: Explicit multilingual export units
- **WHEN** a Chess-results label has unambiguous recognized duration units
- **THEN** exact duration is normalized; unitless ambiguous, unsupported delay/hourglass, conflicting, oversized and overflowing labels retain raw text and return unknown rather than guessed values.

#### Scenario: Native and browser catalogue use
- **WHEN** the standalone helper or projected canonical view receives the same provider clock label
- **THEN** native Rust and Node/Web WASM report equivalent typed facts, while legacy table DTOs and parser admission, authority and capability evidence are unchanged.

### Requirement: Preserve bounds while avoiding redundant XLSX allocations
An owned decoded standings grid SHALL permit transfer of retained values without weakening the borrowed-grid contract, duplicate columns, metadata, ordering or errors. The ZIP decoder SHALL fully reset any reused decompressor between independent archive members and SHALL preserve all progressive byte, ratio, checksum and structural checks.

#### Scenario: Exact borrowed and owned projections
- **WHEN** the same decoded workbook grid is projected through the public borrowed path or owned XLSX fast path
- **THEN** typed rows, duplicate fields, ranking, metadata and errors are identical.

#### Scenario: Independent ZIP member reset
- **WHEN** compressed, stored, corrupt and subsequent valid members are decoded in a workbook
- **THEN** a fully reset reused inflater produces exactly the same values and errors as fresh member-local state; no prior workbook or member can influence output.

#### Scenario: Comparable performance qualification
- **WHEN** allocation and timing evidence is collected for the amended candidate
- **THEN** equal output and identical workload constraints are verified, native/WASM baselines are independently named, and the existing hosted timing screen remains unchanged.
