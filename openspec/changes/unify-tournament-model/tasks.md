## 1. Design and implementation
- [x] 1.1 Inventory immutable stable and experimental DTOs, record provider qualification/authority distinction and source boundary in ADR.
- [x] 1.2 Implement additive canonical model, exact value states and source-preserving ordered Chess-results projection, optional original DTO retention; leave legacy parser unchanged.
- [x] 1.3 Admit opt-in experimental room projection through existing bounded semantic core, shared canonical shapes, observed identity and provisional derived views; no transport.
- [x] 1.4 Add Rust/WASM/TS model and provider support metadata; future provider mapping matrix with design-level fixtures only.
## 2. Qualification
- [x] 2.1 Verify all synthetic fixture families, malformed input/context limits, source unknowns/ties/byes/forfeits/ratings, exact legacy/lean/rich and native/Node/Web parity.
- [x] 2.2 Confirm canonical mapping on authorized local real XLSX fixtures against independently qualified legacy outcome records; publish aggregate-only receipt, not provider bytes or personal rows.
- [x] 2.3 Measure lean/rich canonical overhead and actual legacy hot-path equivalence separately, native and WASM exact output contracts, size and allocations.
- [x] 2.4 Exact-head CI on Linux/macOS/Windows/MSRV, strict OpenSpec, clean native/npm package rehearsal, competitive decoder qualification; independent reviewer and owner approval (no automatic publication).

Evidence: exact runtime source `90fc18a6bcbfb48278a50e301f352194ec67ee04`, CI 52408423233, competitive 52408423229, rehearsal 52408423112; independently accepted and owner-authorized. Final publishable metadata archive qualification remains mandatory before tag.
