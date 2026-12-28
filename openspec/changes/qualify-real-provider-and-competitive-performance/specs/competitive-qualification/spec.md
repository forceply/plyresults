## ADDED Requirements

### Requirement: Fixed lawful source expectations

Qualification SHALL use pinned synthetic/admitted public fixtures and
private official captures with explicit source hashes and independent
semantic expectations. Public repository and artifacts SHALL NOT
redistribute private or unadmitted provider source bytes or person-level rows.

#### Scenario: Official view changes
- **GIVEN** a fixed tournament manifest and changed official semantic digest
- **WHEN** the provider qualification fetches the new response
- **THEN** upstream drift is reported and the expectation remains unchanged.

#### Scenario: Same official facts with regenerated ZIP bytes
- **GIVEN** changed container bytes and unchanged independently verified facts
- **WHEN** the original release reads the new source
- **THEN** raw-byte drift and semantic-parity status are both reported, not conflated.

### Requirement: Independent executable competitor measurement

Qualification SHALL actually execute the qualified published baseline,
generic decode-only workbook readers and applicable independent HTML
comparators, pin package identities and compare equivalent output before
performance claims. GPL competitors SHALL execute out-of-process only.

#### Scenario: Different workload semantics
- **GIVEN** HTML retrieval and parse versus XLSX parse-only
- **WHEN** timing and overlapping facts are measured
- **THEN** retrieval, parse and output contract are separated and missing competitor fields disclosed
- **AND** no unequal byte throughput claim is made.

#### Scenario: R installation or API failure
- **GIVEN** required R runtime or package execution fails
- **WHEN** comparator job reports status
- **THEN** the failure remains visible and cannot count as a passed comparator.

### Requirement: Paired correctness and resource gates

Performance changes SHALL retain all parser semantics, error/resource
limits, native/WASM output parity and security guarantees, and compare
against published 0.1.0 using raw paired measurements, allocation counts
and memory metrics. Any remaining regression SHALL be disclosed.

#### Scenario: Equal grid extraction
- **GIVEN** the same checksum-pinned synthetic workbook across libraries
- **WHEN** native, WASM, Calamine and ExcelJS decode it
- **THEN** full grid equality is verified and only matching workloads compared.

#### Scenario: Temporary allocations reduced
- **GIVEN** a measured hot-path optimization on caller-owned buffers
- **WHEN** candidate and baseline are interleaved on the same corpus
- **THEN** outputs and progressive resource errors remain identical with measured allocations and peak memory reported
- **AND** no unsupported zero-allocation claim is made.
