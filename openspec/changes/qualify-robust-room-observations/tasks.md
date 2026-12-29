## 1. Admission and evidence
- [x] Freeze released strict 0.2 outputs/errors and independently authored synthetic fixture matrix.
- [x] Specify stable typed partial-observation diagnostic and coverage model with documented owner direction (independent release approval remains open).
- [x] Implement partial observation mode with hard resource bounds and quarantine of unresolved/conflicting facts; preserve strict default.
- [x] Qualify exact identities, revision/round ordering, incomplete team scoring, source versus derived seed, color and score rendering.
## 2. Performance and API
- [x] Profile actual typed input and output path against published release; isolate avoidable caller copies.
- [x] Avoid redundant identity index construction and source copies in the valid partial path; verify strict parity and allocation cost.
- [ ] Verify optional selected views avoid extra allocation and exact source facts/uncertainty are preserved in native and generated WASM DTOs.
## 3. Independent acceptance
- [ ] Execute full correctness, adversarial/resource, native/Node/browser and representative same-output paired workload qualification.
- [ ] Preserve official XLSX parity and release gates, document remaining unverified live provider behavior, clean consumer rehearsal.
- [ ] Request separate owner approval for release and consumer migration; no automatic publication or provider-status promotion.

Deferred beyond this patch: cross-revision reconciliation, selected partial views, generalized caller scratch/visitor API and deeper RSS/cold optimization require separate measured qualification. No provider or consumer promotion is implied.
