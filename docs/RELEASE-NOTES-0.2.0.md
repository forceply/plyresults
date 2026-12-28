# PlyResults 0.2.0 — candidate release notes

PlyResults provides a reusable typed tournament-information interface across native Rust, Node and browser WASM. This release candidate adds a bounded, network-free room derivation interface for caller-supplied Chess.com broadcast room facts. Computed standings are provisional, not official results. No provider acquisition, authentication, cache or live-stream client is included.

- Shared model for standings, starting lists, pairing boards and schedules, with explicit identity, missing scores, byes and incomplete matches.
- Lean room output avoids unnecessary roster and schedule allocations; full output includes supplemental tables.
- Improved XLSX decoding and semantic parsing while preserving the published 0.1.0 Chess-results output contract.

The documented local equal-input native XLSX experiment improved median and p95 in all nine cells, and the three comparable full-cell-grid workloads were faster than Calamine 0.41.0. The synthetic 12,500-game room comparison was 8.02× faster for lean and 7.77× for full output relative to the previous application-side implementation on its matching output contract. See the full [XLSX qualification](https://github.com/forceply/plyresults/blob/feat/derive-chesscom-room-tables/docs/qualification/plyresults-020/RECEIPT.md) and [room evidence](https://github.com/forceply/plyresults/blob/feat/derive-chesscom-room-tables/docs/CHESSCOM_ROOM_PROVENANCE.md), including memory tradeoffs and synthetic limitations.

**Not yet a release:** the current candidate has not been validated against an authorized actual Chess.com broadcast room export. The provider-specific readiness gate and separate owner approval remain open. Nothing here authorizes publication. The eventual release commit must explicitly close its qualification gates, record final immutable evidence, and enable Cargo publication to crates.io and npm package publication. If npm requires staged owner approval, verify the exact authorized archive before staging and verify registry integrity afterward; never bypass the registry's approval controls.
