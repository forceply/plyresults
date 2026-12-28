## Why

Current Chess-results XLSX tables and experimental Chess.com room derivation reuse some legacy DTOs but have different identity, source and completeness semantics. Developers need a single durable tournament information interface without false official rankings, name merges, invented results or provider-specific parsing in clients.

## What Changes

- Additive canonical tournament snapshots/views and shared primitives, including exact score text, typed uncertainty, ordered rounds, namespaces, participant roles, board/match/standings facts and source evidence.
- Verified Chess-results XLSX adapter using existing bounded parser and merge; experimental caller-room JSON adapter using preserved PR #4 semantic core.
- Provider qualification matrix Verified / Experimental / Planned orthogonal to source authority and coverage; no network or provider endorsement.
- Same Rust and WASM/TypeScript DTOs; preserve legacy interfaces, optional lossless legacy DTO details rather than mandatory duplication, separately measured richer projection costs.
- Future Lichess, FIDE TRF and Swiss-Manager mapping design and explicit admission prerequisites only.

## Capabilities

### New Capabilities
- `canonical-tournament-model`: shared provider-neutral tournament information and projection contracts.
### Modified Capabilities
None; existing table API remains unchanged.

## Impact

Candidate based on immutable stable XLSX PR #5 revision 3749cb246741d87bf6945a38728d8e09a33a677d. Experimental room core from 3d90b3c22174c12d624dca7cd109140b0a3e439b; source-only baseline retained as fallback, no direct live-provider support. Separate exact release gates and owner authorization; no merge/tag/publish or consumer change in this task.
