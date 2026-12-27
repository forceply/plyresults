## ADDED Requirements

### Requirement: Source admission before extraction
The system SHALL require an independent file-level ownership, license, dependency and fixture-rights review before importing any seed material into the public MIT project, and SHALL omit private context, source and data not explicitly admitted.

#### Scenario: Source or fixture rights are uncertain
- **WHEN** imported code or test data includes unverified third-party or private material
- **THEN** it remains excluded and the qualification receipt identifies the gap without publishing restricted details.

### Requirement: Pure typed semantic parsing
The system SHALL accept caller-supplied bytes or normalized admitted rows without networking or application dependencies and SHALL return deterministic typed tournament facts and explicit unsupported/missing/invalid outcomes, preserving unknown columns and source labels.

#### Scenario: Team and individual standings vary in shape
- **WHEN** reordered multilingual headers, shared ranks, annotated match/game points and tiebreaks are present
- **THEN** parsed fields follow semantic meanings and printed ties, preserve labels and unknown values, and never invent missing data.

### Requirement: Pairings rankings and schedules
The system SHALL qualify supported starting rankings, standings, individual/team round and board pairings, and player/team schedules with correct colors, scores and match identity, and SHALL explicitly distinguish unsupported or absent tables.

#### Scenario: Team boards and unplayed pairings
- **WHEN** a sheet contains multiple round headings, mirrored sides, incomplete games and individual board data
- **THEN** the output faithfully preserves group/round/board identifiers, orientations, available points and absence of results, merging only unambiguous matches and reporting unsupported shapes without guessed rows.

### Requirement: Bounded XLSX and XML decoding
The system SHALL enforce documented progressive archive, decompression, XML, row/column/cell and aggregate memory/resource ceilings before allocations; prohibit unsafe extraction, external entities, macros and formula evaluation; distinguish malformed and resource-limit failures.

#### Scenario: Sparse oversized column or decompression bomb
- **WHEN** a hostile archive lies about sizes, violates decompression/field limits or supplies an overflowed sparse cell reference
- **THEN** parsing terminates deterministically within stated bounds with a typed failure and no invented partial success or file extraction.

### Requirement: One Rust implementation with generated bindings
The system SHALL use one Rust semantic core for native and WASM, with generated versioned TypeScript types, equivalent errors and exact checked outputs, no duplicate TS implementation or framework runtime dependency.

#### Scenario: Equivalent native and web inputs
- **WHEN** each target parses the same admitted fixture bytes and limits
- **THEN** versioned typed output, ordering, warnings and error codes agree exactly, package consumers compile and the browser/Node/Next server smoke passes.

### Requirement: Provider adapter isolation
The system SHALL keep host fetch/cache optional and separate from pure parsing, validate supported endpoint identifiers and redirects, bound requests, honor access/rate limits and label stale provenance.

#### Scenario: Host input is an arbitrary URL or unavailable publication
- **WHEN** an unrecognized URL, unsafe redirect or nonpublished table is provided
- **THEN** the host adapter refuses unsafe fetches, reports the distinct outcome or safe link-out, and never caches malformed results as valid.

### Requirement: Independent comparable evidence and release gate
The system SHALL preserve lawful fixture rights and exact corpus/output hashes, use equivalent-work paired native/WASM/comparator measurements, disclose unsupported cells and resource limits, and require independently verified source/packages and owner authorization before any registry publication.

#### Scenario: Comparator lacks full semantic extraction or package gate is incomplete
- **WHEN** a comparator performs only generic cell decoding, or a release package lacks exact independent parity/provenance evidence
- **THEN** the unequal workload is labeled, no broad fastest claim is made and release remains blocked.
