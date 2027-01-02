<div align="center">

<img src="https://raw.githubusercontent.com/forceply/plyresults/main/assets/logo.png" width="176" alt="PlyResults emblem" />

# PlyResults

**Chess tournament data, in one typed interface.**

[Project website](https://forceply.com/libraries/plyresults) · [ForcePly ecosystem](https://forceply.com)

[![crates.io](https://img.shields.io/crates/v/plyresults.svg)](https://crates.io/crates/plyresults) [![npm](https://img.shields.io/npm/v/plyresults.svg)](https://www.npmjs.com/package/plyresults) [![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE) [![CI](https://github.com/forceply/plyresults/actions/workflows/ci.yml/badge.svg)](https://github.com/forceply/plyresults/actions/workflows/ci.yml)

</div>

PlyResults makes chess tournament information reusable in native applications, web services, and browser tools. Rather than writing a separate parser for every provider or language, developers work with one versioned data model for standings, starting lists, round and board pairings, player histories, and schedules.

- **Official published results:** Read Chess-results Excel exports with tournament-aware semantics and defensive input limits.
- **One semantic core:** MIT-licensed native Rust and generated Node/Web WebAssembly with TypeScript definitions, no network, filesystem or UI dependency in the library. The npm package has no runtime npm dependencies.

- **Measured performance:** 0.3.0 reduces p95 latency in all six native (21–26%) and all six WASM (19–44%) equal-work XLSX benchmarks versus 0.1.0. [Verified results and limitations](docs/qualification/plyresults-030/RELEASE-SCOPE.md).

> **Install 0.4.0:** [Rust crate](https://crates.io/crates/plyresults/0.4.0) · [npm WASM package](https://www.npmjs.com/package/plyresults/v/0.4.0). Native and npm releases use the same Rust semantic core.

> **New in 0.4.0:** Identify explicit Chess.com catalogue indexes, rooms, child references and competition evidence without guessing playable rounds, rankings or complete membership. The bounded native/WASM classifier leaves transport to the host. [Scope and limitations](docs/qualification/plyresults-040-catalogue/RELEASE-SCOPE.md).

> **New in 0.3.0:** bounded Chess.com Events room envelope parsing, stable numeric/FIDE identities, conservative rankings and scoring, explicit support tiers, a normalized clock API, and reduced XLSX allocations. [Release scope and migration](docs/qualification/plyresults-030/RELEASE-SCOPE.md).

> **New in 0.2.1:** extends experimental caller-projected room observations with conflict quarantine, preservation of source occurrences, accepted/coalesced counts, conservative affected-round completion and optional explicitly attested round-local game IDs. Strict 0.2.0 room and verified XLSX interfaces remain unchanged. New Rust API: derive_partial_chesscom_room / derive_partial_chesscom_room_with_scope; Node/Web: parsePartialChessComRoom(bytes, limits?, identityScope?). Default scope is room-global. This is not live Chess.com data-source verification.

## Unified tournament model

One typed model for standings, starting lists, games, team matches, round schedules and player histories, independent of provider. Existing table APIs remain available and do not pay projection overhead. A canonical view contains explicit source/authority/coverage metadata, source-scoped identity claims, exact decimal score text, and distinct missing/unknown/not-applicable/value states. It never guesses identity from a name, invents a missing board or treats provisional calculated standings as official.

| Source | Support | Scope |
|---|---|---|
| Chess-results | **Officially supported** | Qualified provider-supplied XLSX export; independently checked real and synthetic outcomes |
| Chess.com | **Unofficially supported** | Qualified caller-supplied Events room JSON within declared capabilities; unofficial input contract, provisional ranking only, no live transport |
| Lichess broadcasts | **Experimental (not implemented)** | Documented snapshot adapter not yet implemented |
| FIDE TRF | **Experimental (not implemented)** | Local report file adapter not yet implemented |
| Swiss-Manager | **Experimental (not implemented)** | Local tournament file adapter not yet implemented |

These are ForcePly parser admission tiers, not provider endorsement or guarantees of all source values. Officially supported means a qualified documented provider export; unofficially supported means a qualified parser for an unofficial input contract; experimental means limited or unimplemented. Inspect independent input-contract and parser-evidence fields plus scoped room capabilities. All source transport remains the host application's responsibility. Derived rankings are never official.

```rust
use plyresults::{ParseLimits, tournament::{parse_tournament_xlsx, ChessResultsContext, provider_support}};
fn example(bytes: &[u8]) -> Result<(), plyresults::PlyResultsError> {
    let snapshot = parse_tournament_xlsx(bytes, None, &ChessResultsContext::default(), &ParseLimits::default())?;
    println!("{:?}", snapshot.source.authority);
    let supported = provider_support();
    Ok(())
}
```

```ts
import { parseTournamentXlsx, parseExperimentalChessComRoom, providerSupport } from 'plyresults';
const snapshot = parseTournamentXlsx(xlsxBytes); // local caller-supplied bytes
const rich = parseTournamentXlsx(xlsxBytes, 'standings', { retain_provider_details: true });
// Unofficially supported parser within scope; caller supplies bounded JSON, not a web URL.
const provisional = parseExperimentalChessComRoom(roomJsonBytes, { requested_views: ['standings'] });
// Request raw source observation game/round/roster IDs explicitly if needed.
const observed = parseExperimentalChessComRoom(roomJsonBytes, { include_observations: true });
console.log(providerSupport());
```

Lean canonical output is the default: existing owned fields are moved where practical rather than retaining two full representations. Set `retain_provider_details: true` for exact original parsed legacy tables/minimal room DTOs (not raw files). Loss visibility is explicit (`omitted_provider_detail`); optional room observations return `null` unless requested. A scalar fact omitted on the wire means `Missing` exactly (Rust deserialization restores it); explicit `Unknown`, `NotApplicable`, zero or other values are never omitted. TypeScript optional fact fields can be normalized with `factOrMissing(field)`. Room view selection skips unnecessary pairing materialization for standings-only consumers. The canonical team+boards API also uses the existing ambiguity-safe merge and returns its report. See [ADR-005](docs/adr/005-canonical-tournament-facts.md) and [qualification scope](docs/qualification/plyresults-020/RELEASE-SCOPE.md) for guarantees, caveats and release gating.

## Capabilities & Scope

See [docs/COVERAGE_MATRIX.md](docs/COVERAGE_MATRIX.md) for the full input/output support matrix and explicit non-goals.

- **Supported sheets:** Team and individual standings (`art=0`/`art=1`), starting rank lists (`art=0`), team round pairings (`art=2`), team board-by-board pairings (`art=3`) with validated round + team-name merging (`MergeReport`), individual pairings (`art=2`), round schedules (`art=14`), player history cards (`art=9`), and derived round/team/player schedules.
- **Semantic fidelity:** Multilingual and reordered headers, footer tie-break annotations (`Tie BreakN:` / `WertungN:`), forward-filled shared ranks (`rank_shared`), preserved unknown columns, and strict distinction between missing (`None`/`null`), zero (`"0"`), `unplayed`, `bye`, and `forfeit`.
- **Progressive untrusted-archive safety:** Enforces input size, ZIP entry count, per-entry and aggregate actual decompressed bytes, compression ratio (defeating zip bombs before allocation), CRC-32 and local/central header consistency, path traversal and duplicate entry rejection, forbidden `<!DOCTYPE>`/DTD, XML depth/events, row/column/sparse-index (`XFD1`) caps, and cell-byte limits. Never decompresses embedded flag images or evaluates formulas/macros.
- **Pure boundaries:** Core parsing never performs HTTP requests or caching. Optional network-free helpers validate allowlisted Chess-results URLs and classify HTML `"Record not found"` responses as `ErrorCode::NotPublished`.

## Usage

### Native Rust

```sh
cargo add plyresults@0.4.0
```

```rust
use plyresults::{
    merge_pairings_with_boards, parse_xlsx_board_pairings, parse_xlsx_standings,
    parse_xlsx_standings_with_limits, parse_xlsx_team_pairings, EventKind, ParseLimits,
};

fn example(
    standings_xlsx: &[u8],
    pairings_xlsx: &[u8],
    boards_xlsx: &[u8],
) -> Result<(), plyresults::PlyResultsError> {
    let standings = parse_xlsx_standings(standings_xlsx)?;
    assert_eq!(standings.kind, EventKind::Team);

    // Custom progressive bounds:
    let strict = ParseLimits { max_rows: 2_000, ..ParseLimits::default() };
    let _bounded = parse_xlsx_standings_with_limits(standings_xlsx, &strict)?;

    // Merge art=2 team pairings with art=3 individual board pairings (never guesses ambiguous matches):
    let mut pairings = parse_xlsx_team_pairings(pairings_xlsx)?;
    let boards = parse_xlsx_board_pairings(boards_xlsx)?;
    let report = merge_pairings_with_boards(&mut pairings, &boards);
    assert!(report.ambiguous_matches.is_empty());
    Ok(())
}
```

### Node.js / TypeScript (Generated WASM)

Install the Rust-backed Node/Web package with `npm install plyresults@0.4.0`.

```ts
import { readFileSync } from 'node:fs';
import {
  parseXlsxStandings,
  parseXlsxTeamPairings,
  parseXlsxBoardPairings,
  mergePairingsWithBoards,
  PlyResultsError,
} from 'plyresults';

try {
  const standings = parseXlsxStandings(readFileSync('standings.xlsx'));
  const pairings = parseXlsxTeamPairings(readFileSync('pairings-art2.xlsx'));
  const boards = parseXlsxBoardPairings(readFileSync('boards-art3.xlsx'));
  const { table, report } = mergePairingsWithBoards(pairings, boards);
  console.log(standings.rows.length, table.rounds.length, report.matched_matches);
} catch (err) {
  if (err instanceof PlyResultsError) {
    console.error(err.code, err.detail, err.rawMessage);
  }
}
```

### Next.js Server-Only Integration (App Router / Vercel)

Configure `serverExternalPackages` in `next.config.mjs` so Next.js traces `plyresults_bg.wasm` into the server function bundle without leaking WASM into client browser chunks:

```js
/** @type {import('next').NextConfig} */
const nextConfig = {
  serverExternalPackages: ['plyresults'],
};
export default nextConfig;
```

```ts
// app/api/tournament/route.ts
import { NextResponse } from 'next/server';
import { parseXlsxAuto, PlyResultsError } from 'plyresults';

export const runtime = 'nodejs';

export async function POST(req: Request) {
  const bytes = new Uint8Array(await req.arrayBuffer());
  try {
    return NextResponse.json(parseXlsxAuto(bytes));
  } catch (err) {
    if (err instanceof PlyResultsError) {
      return NextResponse.json(err.toJSON(), { status: 422 });
    }
    throw err;
  }
}
```

## Performance evidence

**0.2.0 (equal-work qualification):** Equal-input tests against published 0.1.0 show approximately 20–24% lower native median latency for full standings parsing and lower native median/p95 latency in all six final hosted cells. The optimized decoder also beat Calamine 0.41.0 on all three matched full-cell-grid workloads (41, 500 and 5,000 rows) in the documented V4 experiment. Native/WASM output parity remains required. These are scoped benchmark observations, not a universal workbook or tournament-parser speed claim.

| Final hosted workload | Native improvement vs 0.1.0 | WASM improvement vs 0.1.0 |
|---|---:|---:|
| Equal decode and complete standings (41, 500, 5,000 rows) | **19–24% lower median latency** | **25–42% lower median latency** |
| Matched generic full-cell-grid decode (41, 500, 5,000 rows) | **1.06–1.09×** Calamine 0.41.0 | **2.88–3.22×** ExcelJS 4.4.0 |

The [final same-commit qualification](https://github.com/forceply/plyresults/actions/runs/52408423229) includes raw paired data, output equivalence, p95 and memory; [canonical projection methodology](docs/qualification/canonical-020/README.md) distinguishes richer output from equal work, and [earlier evidence](docs/qualification/plyresults-020/RECEIPT.md) retains comparison details and limitations. These results concern specific workloads, not universal superiority. Native RSS was 0.94–1.00× and WASM RSS 1.01–1.04× the published baseline on the final hosted lanes.

The optional Chess.com room projection is unofficially supported within declared capabilities and accepts caller-supplied JSON only. No live Chess.com endpoint or automated provider access is qualified. Provisional ranking and unqualified formats retain their scoped experimental evidence.

### Historical 0.1.0 development baseline

Development baseline measurements (pre-final locale fixes, not a claim of exact final-release timings) on Linux x86_64 (Intel Xeon E5-1620 v2 @ 3.70 GHz), `rustc 1.97.1` (`opt-level = "s"`, LTO), `wasm-bindgen 0.2.131`, `Node.js v24.13.0` over identical synthetic `.xlsx` inputs. Native Rust and Node WASM produced identical JSON SHA-256 digests on each measured baseline workload. Full methodology, fixture SHA-256s, and comparator licenses live in [docs/PROVENANCE_AND_COMPARISONS.md](docs/PROVENANCE_AND_COMPARISONS.md).

### Full Semantic Parsing vs. Decode-Only Comparators

| Workload | `plyresults` Native (Full Semantic) | `plyresults` WASM (Full Semantic) | `calamine 0.41.0` (Rust, Decode-Only*) | `exceljs 4.4.0` (Node, Decode-Only*) |
| :--- | :---: | :---: | :---: | :---: |
| 41 rows (`4.2 KB`) | **0.474 ms** (RSS 3.1 MiB) | **1.041 ms** | 0.311 ms | 4.022 ms |
| 500 rows (`26.1 KB`) | **4.557 ms** (RSS 4.0 MiB) | **9.256 ms** | 2.870 ms | 17.140 ms |
| 5,000 rows (`241.4 KB`) | **44.785 ms** (RSS 13.0 MiB) | **93.005 ms** | 29.301 ms | 178.987 ms |

<sub>*Unequal workload: `calamine` (68 Rust crates) and `exceljs` (193 npm packages) perform generic cell extraction only without tournament header/tiebreak/shared-rank/pairing semantics or progressive zip-bomb ratio enforcement. On native decode-only, `calamine` is ~1.35x–1.5x faster than `plyresults` (`0.420 ms` / `4.113 ms` / `44.018 ms` at `opt-level = "s"`).</sub>

- **Development baseline WASM artifact size:** `539.5 KiB` raw / `160.0 KiB` gzipped (`0` npm runtime dependencies).
- **Initialization:** `2.02 ms` standalone Node.js `initSync()`, `5.09 ms` Next.js 15 server cold init (`0.63 ms` warm median parse across 25 requests; `0` matches in `.next/static`).
- **Adversarial rejection:** 1 MiB zip bomb rejected in `0.0007 ms` native / `0.034 ms` WASM; `XFD1` sparse column overflow rejected in `0.010 ms` native / `0.051 ms` WASM.

## Development & Verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo +1.88.0 test --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
npm run build:wasm
npm test
openspec validate --all --strict --no-interactive
```

## ForcePly ecosystem

PlyResults provides the tournament information layer in the [ForcePly](https://forceply.com) family of permissively licensed chess libraries. It complements [GigaChess](https://github.com/forceply/gigachess) for chess rules, [GigaBoard](https://github.com/forceply/gigaboard) for interactive boards, and [ChessDB](https://github.com/forceply/chessdb) for database queries. None of those are required to use PlyResults.

## License

MIT — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Chess-results and other provider names identify intended input formats only, not affiliation or endorsement.

### Normalize time controls without a tournament
Use the same core as canonical snapshots, with an explicit provider and original clock label.

```ts
import { normalizeTimeControl } from 'plyresults';
const time = normalizeTimeControl('180+2', 'chess_com');
if (time.state === 'value') console.log(time.value.compact); // 3+2
```

Rust: `normalize_time_control(Some("180+2"), TournamentProvider::ChessCom)`. A canonical snapshot carries the optional normalized fact and its existing raw metadata label. Unknown/ambiguous inputs remain unknown; preserve the raw label for display fallback. No unitless Chess-results numbers are guessed.

### Chess.com catalogue classification

Version 0.4.0 adds optional metadata-only Chess.com Events catalogue classification. It does not interpret playable rounds or acquire provider data. The separately qualified published 0.3.0 room projection remains unchanged. With `room-json` use `plyresults::catalogue::classify_chesscom_catalogue_json(bytes, &CatalogueLimits::default())`; the generated JS/WASM binding is `classifyChessComCatalogue(bytes, limits?)`. Explicit index, room and unknown results are distinct; children are room references, and a missing list is not an empty list. The room identity has an independently classified competition structure (team, individual, unknown, conflicting) and preserves explicitly supplied format metadata. No standings, source availability or complete membership is inferred. See the [0.4.0 release scope](docs/qualification/plyresults-040-catalogue/RELEASE-SCOPE.md).
