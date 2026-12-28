## 1. Qualification and acceptance

- [ ] 1.1 Freeze documented endpoints/schema and admitted real fixture manifest; independently specify exact expected fields, missing/partial cases and source attribution.
- [ ] 1.2 Implement bounded provider DTO parser, test each supported endpoint and contradictory/unknown/duplicate records; no transport or PGN dependency.
- [ ] 1.3 Expose generated Rust/WASM interfaces; test Node and Chromium/WebKit/Firefox equivalence, malformed inputs, memory and revision cases.
- [ ] 1.4 Measure equal-contract parsing native/WASM against pinned baseline/typed comparator where supported; cold/warm p50/p95, RSS/heap/allocation, raw digests, full parity and differences.
- [ ] 1.5 Run strict OpenSpec, Rust MSRV/platform CI, independent archive/consumer rehearsal and review. No publication or application integration without separate approval.
