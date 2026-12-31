# PlyResults 0.3.0 release candidate scope

**Unpublished.** The owner approved the 0.3.0 version and preparation of a release candidate, not publication. Cargo `publish = false` and npm `private: true` are mandatory during qualification. No tag, merge or registry operation is authorized. Published installation remains 0.2.1.

The single Rust core is available through native Rust, generated Node/Web WASM and TypeScript. Existing verified Chess-results XLSX functions, canonical data and errors are unchanged. Chess.com support is scoped rather than blanket:

| Caller-supplied format | Verified parser facts | Still experimental or unsupported |
| --- | --- | --- |
| Individual standard Swiss | Roster, identity, pairings, schedule, observed standard points | Provisional ordering only; official ranks not supplied |
| Individual match or knockout | Identity, pairings, schedule and observed totals | No official or derived knockout placements |
| Team match (global board numbering included) | Observed pairings/groups/board scores; match-point sums only with truthful completion attestation and supported rules | Unattested completion and official tiebreak order withheld |
| Other declared round-robin / team Swiss | Synthetic qualification only | Actual provider format not independently established |
| Unknown/conflicting format or scoring | Observed facts only when safely admitted | Rankings withheld |
| Any room | No network retrieval | Official rank and live transport not provided |

`chesscom_room_capabilities()` (Rust) and `chesscomRoomCapabilities()` (Node/Web) expose a typed capability/admission matrix. Provider-wide `providerSupport()` and room snapshots retain the experimental level because actual provider availability, full format coverage and official rankings are outside the parser's contract. Verified parser evidence does not make a provisional score official. See [actual evidence and provenance](../../CHESSCOM_ROOM_PROVENANCE.md).

## Consumer migration
- Rust source-level minor-version change: source observation structs have new optional fields and `IdentityNamespace` / `RoomConflict` have new variants. Use `..Default::default()` for newly constructed observations where applicable and explicitly handle or conservatively reject future enum variants.
- The wire model preserves optional fields when present; canonical room rows also carry genuine source identities. Never synthesize a Chess.com username from a numeric room ID or join by name.
- Request only required views. A nonranking or unsupported format may return no standings view (including when standings alone was requested); check warnings and available views, display participants/pairings/schedule without inventing ranks.
- Strict observation errors are explicit. Partial mode returns original typed occurrences, accepted/coalesced/quarantined diagnostics and affected completion guards. Irreparable roster identity, envelope or resource errors remain hard failures.
- Team match completion is not inferred from raw board count. Attest accurate expected boards or published round completion only when supported by source/organizer evidence. Provisional sorting is not official standings.
- Fetching, rate limits, authentication/caching and source permission are host responsibilities.

## Publication gate
First qualify exact closed-gate archives and fresh external Rust/npm consumers. Owner may later authorize a separate metadata-only gate opening, exact publishable-byte rehearsal and release; no current credentialed workflow or tag is requested.
