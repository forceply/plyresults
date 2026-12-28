## Context

Lichess offers a documented public broadcast JSON contract and PGN relay; interpreting tournament information must be independent of transport and game notation.

## Goals / Non-Goals

Admit bounded pure Rust/WASM parsing of documented tournament listing/detail, round metadata/player data and team standings; distinguish source-asserted from derived, incomplete data and revisions. Applications own authorized fetch and PgnVault game parsing.

## Decisions

Pin official OpenAPI 96cb4b27 and actual admitted snapshots. Model source-scoped IDs, event/round hierarchy, status/time fields, team/player/standings facts, optional values, expected/observed coverage and explicit source assertion vs derivation. Pure byte-to-typed DTO API; generated WASM identical. Apply progressive byte/depth/count/string limits, fail on contradictory duplicate IDs and malformed known fields, retain compatible unknown-field diagnostics. Round updates are immutable snapshots; app owns merging and refresh. No hidden endpoints or PGN parser. Optional fields and future provider schema additions must not imply invented results. Compare same JSON with litchee typed model if equivalent, not retrieval timings. Verify rights for each capture; broadcast archive's separate CC BY-SA 4.0 terms do not automatically license JSON. Public synthetic and permission-admitted private golden evidence. Use ordinary documented access, stop 403/429; no collector embedded.

## Risks / Trade-offs

Unknown provider schemas/record versions, source rights and incomplete published data are explicit gates; preserve correctness and truthful claims. Avoid broad runtime dependencies and unlike-workload speed comparisons.
