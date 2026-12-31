# Chess.com room derivation admission

The owner authorized extraction of reusable tournament derivation behavior. The private application baseline was reviewed at `66178135edf2ed5517cdd69019002682a4de2ebd`; relevant table-synthesis history (`84399900`, `3177abbe`, `dbc12ed4`, `6db97451`) is owned by the project owner. The integration's provider HTTP and broadcast-game logic was excluded. Provider input field names are minimal independently defined interface facts, not copied application DTO source; a different author alias appeared in mixed provider/transport history and that file was not copied. The new derivation is original Rust, not a private application source dump; it preserves useful observed semantics and corrects known name-only identity and partial scoring problems. No credentials, private application context, third-party room bytes, player/operational data, PGN or live moves are admitted. Public CI uses generated synthetic fixtures only. Actual provider captures, if qualified, remain local and privately checksum recorded.

## Independent local legacy comparison, 2026-12-28

The comparison included the actual prior owner-controlled pure table module in an isolated temporary harness, with its unmodified DTOs and same typed synthetic input. The legacy source is not redistributed. Provider and host IO were excluded from both sides. Linux x86-64, Intel Xeon E5-1620 v2; Rust 1.97.1, identical `opt-level=s`, LTO and one codegen unit; alternating implementations, three warmups and 25 iterations (seven for the 2,500-player case). The corpus is deterministic: sequential anonymous synthetic identities, 8/10 explicit rounds, rotating adjacent opponents, alternating 1-0/0-1/draw results. The [preserved experimental branch room_bench example](https://github.com/forceply/plyresults/blob/3d90b3c22174c12d624dca7cd109140b0a3e439b/examples/room_bench.rs) reproduces these input dimensions and current-library measurements. Exact normalized ranks, points, SB and wins and pairings' board/participant identities matched legacy for all three workloads. Date/identity/unknown, partial team and full DTO corrections are independently regression-tested, not waived in favor of old incorrect behavior.

| Players / games | Legacy median | Lean median | Full median | Legacy → lean/full speedup |
|---|---:|---:|---:|---:|
| 64 / 256 | 0.720 ms | 0.323 ms | 0.378 ms | 2.23× / 1.90× |
| 512 / 2,560 | 10.462 ms | 4.183 ms | 4.542 ms | 2.50× / 2.30× |
| 2,500 / 12,500 | 238.380 ms | 29.737 ms | 30.676 ms | 8.02× / 7.77× |

Allocation metering in a separate instrumentation pass (alloc/realloc count, requested cumulative bytes, peak incremental live allocated bytes, and retained output bytes before drop; not process RSS). Lean is the comparable standings+pairings operation; even lean has richer typed result/metadata fields than legacy. Full additionally returns a starting list and schedule. Both outputs are owned by design and not literally allocation-free.

| Players | Operation | Alloc/realloc calls | Requested bytes | Peak incremental bytes | Retained bytes |
|---:|---|---:|---:|---:|---:|
| 64 | Legacy | 7,698 | 309,940 | 172,463 | 88,357 |
| 64 | Lean | 2,525 | 230,254 | 191,242 | 133,079 |
| 64 | Full | 2,676 | 257,074 | 191,242 | 147,637 |
| 512 | Legacy | 77,332 | 3,092,461 | 1,652,620 | 834,879 |
| 512 | Lean | 22,707 | 2,057,770 | 1,743,300 | 1,273,721 |
| 512 | Full | 23,758 | 2,266,240 | 1,743,300 | 1,383,913 |
| 2,500 | Legacy | 389,001 | 15,592,219 | 8,052,642 | 4,082,733 |
| 2,500 | Lean | 110,521 | 9,997,909 | 8,456,430 | 6,221,116 |
| 2,500 | Full | 117,748 | 11,048,919 | 8,456,430 | 6,754,752 |

Cumulative requested allocations and calls fall in every measured case; peak remains 5–11% higher because the result retains more data, explicitly shown. Dense participant indices, borrowed common IDs/results, pre-sized output, and compact one-entry-per-scored-game SB scratch avoid the previous repeated identity strings and quadratic seeding lookup. Future performance gates compare same inputs, same output tier, exact semantic parity, and disclose material regressions rather than relying on absolute runner times.

## Current outstanding release gate

A direct lawful public Chess.com `searchv2` request from the build server returned HTTP 403. No restriction was bypassed, no third-party data was saved in the repository, and no actual-room parity claim is made. An authorized actual provider room capture is required before actual provider qualification and release approval. Synthetic and legacy-equivalent evidence does not satisfy this gate.

### Lawful real-room qualification protocol

The official [Chess.com Published Data API](https://www.chess.com/news/view/published-data-api) documents online tournament endpoints, not the over-the-board broadcast room JSON interface used by this pure projection. The [event broadcast guide](https://support.chess.com/en/articles/9676848-how-can-i-broadcast-my-event-on-chess-com) describes organizer-supplied broadcast data, not an admission or redistribution license for room JSON. The [Chess.com user agreement](https://www.chess.com/legal/user-agreement) includes restrictions on automated dataset creation. Do not scrape undocumented or blocked endpoints, bypass access restrictions, or reuse credentials. Obtain permission for the intended fixture capture and use from the relevant rights holder, or a provider/organizer-controlled export whose permitted provenance is established. An independent organizer PGN or standings dataset can qualify game/score semantics but is not evidence of compatibility with an actual provider room envelope.

For authorized actual room capture qualification, keep bytes in private local storage only, record permission scope, source, capture UTC, format/envelope revision, byte size and SHA-256; never add actual third-party or personal data to the public repository/CI artifacts. Cover individual and team rooms with partial and final rounds, explicit IDs and ambiguous names, missing/bye/forfeit/unplayed scores, board numbers and colors, schedules and team match completeness. Compare exact normalized supported facts against the authorized provider record and independently verified official standings when present; record intentional provisional ranking differences and unsupported/unknown fields. Verify native, Node and browser WASM parity on the same permitted input with bounded input failures. Public receipt contains aggregate counts, non-identifying diagnostics, permission status and reproducible synthetic tests only. Re-open the gate for review if the provider envelope or required scoring semantics differ; no silent waiver or production compatibility claim.

Status: this step has not been completed. Public CI qualifies the deterministic typed projection only. A narrower release without actual provider compatibility would require an explicit change of scope and independent/owner review, not a green synthetic suite alone.

## 0.2.1 candidate: partial source observations

The additive experimental partial API retains the typed original room and accounts
for each game occurrence, including coalesced identical duplicates and explicit
quarantine with source ordinals. Identity resolution remains conservative:
room-global game IDs are the default; caller-attested round-local scope requires
an independently resolved declared round. Contradictory or ambiguous observations
are not assigned fabricated participants, rounds, or official ranks. Board points
are observed; affected team match completion and derived final points are withheld.
Unresolvable participant identity graphs and resource failures remain hard errors.
There is no acquisition behavior or real-provider certification change.

## Actual caller-supplied Events envelope candidate, 2026-12-31

The candidate adds numeric Events identities and scoped canonical projections, explicit lifecycle and bye/forfeit handling, conflict quarantine, standard compound board/match scoring and observed global-board team grouping. It remains **experimental** in the public support API until owner accepts a narrowly reviewed support scope. The earlier broad live-provider gate remains separate. No HTTP code, acquisition bypass, credential or third-party raw data is included.

The [aggregate manifest](../qualification/chesscom-real-manifest.json) fixes the SHA-256 and shape of 12 privately retained observations: 16,618 game occurrences, zero dropped/coalesced/quarantined. File-only native verification independently matched individual game points by source ID for supported standings, unranked score totals and roster identity conservation for nonranking rooms, and team board point sums and round/team-pair groups. Actual native / Node WASM / Web WASM (loaded in Node) canonical snapshots agreed exactly on all 12; partial Node/Web results also matched. Two real-scale team observations contain 4,072 boards / 1,018 observed match groups and 4,516 boards / 1,129 groups, respectively; 11 and 3 forfeits recognized. No automatic expected board count was inferred. All team match points and ranks remain withheld in those raw snapshots.

One Swiss actual observation has 233 derived participant rows and 2,190 games including four explicit byes. The separately obtained official XLSX source exported 150 ranks; 137 uniquely matching exact normalized name+federation rows agreed in both points and ranks. The XLSX does not provide a FIDE identity column and the remaining thirteen rows were not claimed as matched. A second actual Swiss observation has 228 participant rows and 1,470 games including six byes. A prior official manifest records 228 rows but the exact official XLSX bytes were not available in this review, so official rank parity is not claimed for that second observation.

Official team placement requires event-specific tiebreaks: [2024 Olympiad regulations](https://handbook.fide.com/files/handbook/Olympiad2024.pdf) and [2024 official results](https://www.fide.com/india-triumphs-at-45th-chess-olympiad-winning-both-open-and-womens-competitions/) distinguish tied match-point ranks. The [2026 official result](https://www.fide.com/uzbekistans-dream-finish-olympiad-gold-in-samarkand/) confirms official medal order is not determined by the generic game-point secondary sort. Explicit provider standings or a separately qualified tournament-specific model are needed; observed game sums do not establish official placement. For a separate private diagnostic only, the 2024 and [2026 organizer regulations](https://handbook.fide.com/files/handbook/Olympiad2026MainCompetition.pdf) attest four players and standard 2/1/0 match scoring. An ephemeral caller-attested copy with `expectedBoards=4` reproduced independent match-point sums for all 188 and 206 teams respectively, across all 2,147 match groups. The 2024 official top-six match totals agreed (explicit USA/United States of America country-label equivalence), but the generic provisional order differed from the official podium in both years. This is not a license to infer board count or official placement inside the parser.

Private reproduction, with independently authorized files only (no automated retrieval):
```sh
cargo build --locked --features room-json --example native_oracle_cli --example partial_room_oracle
python3 qualification/real_chesscom_provider.py --native target/debug/examples/native_oracle_cli --partial target/debug/examples/partial_room_oracle --manifest qualification/chesscom-real-manifest.json --file AUTHORIZED_CAPTURE.json
npm run build:wasm
node qualification/real_chesscom_wasm.mjs target/debug/examples/native_oracle_cli AUTHORIZED_CAPTURE.json
```
Repeat `--file` per supplied capture. Only source hashes, counts and aggregate conservation results are emitted. No private files may enter hosted CI. The local manual verifier is deliberately not a hosted download job.

Public qualification: thirteen checksum-bound anonymous structural fixtures in `fixtures/room/manifest.json`, independently authored adversarial Rust cases, generated 233-player/2,190-game, 228-player/1,470-game and 206-team/4,516-board inputs. Native/Node/Web exact parity and Chromium/Firefox/WebKit hosted browser checks exercise these synthetic dimensions, not the private files.

**Recommended scope after hosted/owner review:** caller-supplied known-format individual Swiss observation parsing and roster/pairings/schedule semantics have actual-input evidence; provisional points/ranking must remain distinct from official standings. Individual match/knockout supports observations only. Team global-board pairing and observed point sums are actual-qualified, while final match scoring requires caller-attested completion and official team ranks remain outside the current scope. Round-robin and uncommon edge cases have synthetic evidence only; live transport, acquisition legality/availability, arbitrary variants and scoring systems are not certified. No automatic public promotion or release.


## Provider tier terminology (0.3.0 candidate)
Owner-approved classification supersedes the earlier provider-wide experimental label for caller-supplied Chess.com data: unofficially supported denotes scoped qualified parsing of an unofficial input contract. It does not alter the preceding private capture restrictions, authorize acquisition or change the independent capability evidence, official-rank boundary or transport gate. Chess-results documented XLSX is officially supported; the unimplemented future integrations report experimental with explicit not-implemented evidence. Provider-wide labels are library support labels, not source endorsement.
