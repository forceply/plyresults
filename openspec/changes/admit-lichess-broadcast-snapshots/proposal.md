## Why

Lichess offers a documented public broadcast JSON contract and PGN relay; interpreting tournament information must be independent of transport and game notation.

## What Changes

Admit bounded pure Rust/WASM parsing of documented tournament listing/detail, round metadata/player data and team standings; distinguish source-asserted from derived, incomplete data and revisions. Applications own authorized fetch and PgnVault game parsing.

## Capabilities

### New Capabilities

- `lichess-broadcast-snapshots`: Lichess offers a documented public broadcast JSON contract and PGN relay; interpreting tournament information must be independent of transport and game notation.

### Modified Capabilities

None.

## Impact

PlyResults follow-up separate from 0.2 release. See `docs/research/TOURNAMENT-PROVIDER-LANDSCAPE-2026-12-28.md`. No package publication or consumer migration authorized.
