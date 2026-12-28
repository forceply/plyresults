## Why

Live room feeds list games and participants but often do not publish authoritative standings. Developers need a reusable, bounded derivation of current standings, starting lists, match and board pairings and round schedules without duplicating provider-specific logic. Room-derived data must never masquerade as official tournament results.

## What Changes

- Admit owner-controlled pure tournament derivation behavior and independently implement a minimal typed Chess.com room input projection. No live retrieval, auth, moves, clocks, credentials, host caches or subscription code.
- Provide native Rust and identical Node/Web WASM operations producing existing versioned tournament table DTOs and explicit derivation metadata, warnings, scoring assumptions and incomplete/ambiguous outcomes.
- Qualify same-result cases against the previous host implementation, and intentionally correct ambiguous identity, round collision, unfinished match and unknown result/rank behavior. Compare actual public provider JSON locally without redistributing provider bytes; CI uses original synthetic cases.

## Capabilities

### New Capabilities

- `chesscom-room-derivation`: Derive non-authoritative tournament tables from a bounded caller-supplied room projection, using the same semantic core in Rust and WASM.

## Impact

Target 0.2.0 additive API. Existing XLSX behavior remains unchanged. Consumer migration and package publication are separately owner-authorized after independent verification. No direct provider integration or official standings claims.
