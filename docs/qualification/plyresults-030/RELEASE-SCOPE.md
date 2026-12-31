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


### Source-proven follow-up: unpaired and non-played scores

- A genuine organizer XLSX round presented 51 explicitly `not paired` rows with raw `0`, no named opponent. A separate combined workbook presented two such future rounds (102 rows), and another round with 48 named pending pairings. A completed-round export contained 150 actual paired games, including 29 draws, 66 black wins, 54 white wins and one forfeit. The earlier release and first RC misclassified unpaired records as byes. The amended parser emits `unpaired`, non-applicable opponent/outcome, source label and result lexeme; blank opponents without an explicit label emit `unknown`. The raw `0` is not a game score. Consumers should display pairings unavailable when only unpaired entries exist, not create opponent or result rows. Do not infer withdrawal status or future publication from placeholders alone.
- An actual Chess.com decisive result accompanied by `termination: Unplayed` matched the official organizer's `- - +` export for both participants. Two actual non-played draws also matched both participant identities and their official `½ - ½` exports. Treat explicit recorded decisive/default values as forfeits, and non-played draws as `awarded`, conserving points without a played win or legal game outcome. Explicit current unfinished lifecycle states still take precedence; empty or unknown scores remain withheld. Generic derived tie-breaks are not official.
- Empty/whitespace-only title facts are missing; known explicit game title fallback may be retained. Legacy `/tnrWZ.aspx?tno=<digits>` source URLs now resolve through the same validated canonical reference API; reject missing, malformed, zero or duplicate identifiers, and conflicting path/query identity. No transport code added.
- The additional aggregate manifest contains 35 private observations, 9,029 game occurrences, independent source-ID points or team group verification, all admitted with zero coalescing/quarantine. Status totals: 8,000 played; 50 bye; 32 forfeit; 945 unplayed; 2 awarded. Includes five real round-robin rooms and 17 explicit half-point scored byes. Original twelve still independently pass. Capture sets may overlap and are not a unique event count. Public qualification uses generated anonymous structural fixtures only; no actual provider bytes or player data redistributed.
- New Rust and TypeScript pairing status variants `unpaired`, `unknown`, `awarded`; canonical GameStatus includes `unpaired` and `awarded`. Raw individual/history DTOs have optional explicit unpaired labels. Consumers using exhaustive matches should handle these states. The raw lexical result is retained deliberately for provenance; no score may be inferred from unpaired or unknown status.
