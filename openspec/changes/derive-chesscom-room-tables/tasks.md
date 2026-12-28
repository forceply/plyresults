## 1. Admission and contract
- [x] 1.1 Verify pure legacy derivation authorship and exclude private/provider data, auth, networking, live moves and restricted code; record sanitized provenance.
- [x] 1.2 Define versioned projection, derivation semantics, limits, source status and unsupported cases.

## 2. Implementation
- [x] 2.1 Implement bounded JSON and typed projection, validation and deterministic identity/round membership.
- [x] 2.2 Implement individual/team standings, starting list, pairings/boards and round schedule. Distinguish incomplete or ambiguous facts and preserve scoring assumptions.
- [x] 2.3 Expose native Rust and generated WASM/TS binding through one semantic core; retain previous XLSX contracts.

## 3. Independent qualification
- [ ] 3.1 (Synthetic native/WASM qualified; actual provider request HTTP 403; documented OTB room export permission and actual fixture still required.) Original synthetic semantic/error regressions and native/Node/Web parity; authorized actual-room captures local only, verified against provider payload and independent supported facts; see docs/CHESSCOM_ROOM_PROVENANCE.md.
- [ ] 3.2 (Legacy equivalence and allocation/time comparison complete; hosted candidate gates pending.) Compare equivalent legacy-derived outputs and timings locally; document intentional corrections and limits of source data. Run full existing multi-platform CI and non-publishing archive rehearsal.
- [ ] 3.3 Obtain independent technical/provenance review and separate owner authorization for 0.2.0 native/npm publication. Consumer migration only after verified registry release.
