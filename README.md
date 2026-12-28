<div align="center">

# PlyResults

**Typed, bounded chess tournament results parsing — one Rust core for native apps and Node/Web WASM.**

[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE) [![CI](https://github.com/forceply/plyresults/actions/workflows/ci.yml/badge.svg)](https://github.com/forceply/plyresults/actions/workflows/ci.yml)

</div>

PlyResults is a standalone MIT library that parses official Chess-results `.xlsx` tournament exports—both individual and team events—into stable, versioned, typed records using a single `#![forbid(unsafe_code)]` Rust implementation:

- **Native Rust crate (`plyresults`):** Minimal dependency graph (`miniz_oxide`, `quick-xml`, `serde`; MSRV `1.88`) with zero network, filesystem, or UI dependencies.
- **Generated npm package (`plyresults`):** Compiled from the exact same Rust core to WebAssembly (`wasm32-unknown-unknown`) with strict TypeScript declarations, zero npm runtime dependencies, and dual Node/server (`plyresults`) + browser/edge (`plyresults/web`) ESM entrypoints.

> **0.1.0 released:** [Rust crate](https://crates.io/crates/plyresults/0.1.0) and [npm WASM package](https://www.npmjs.com/package/plyresults/v/0.1.0) are published and checksum-verified. The 0.2.0 room API and performance changes below are still development candidates.

## Capabilities & Scope

See [docs/COVERAGE_MATRIX.md](docs/COVERAGE_MATRIX.md) for the full input/output support matrix and explicit non-goals.

- **Supported sheets:** Team and individual standings (`art=0`/`art=1`), starting rank lists (`art=0`), team round pairings (`art=2`), team board-by-board pairings (`art=3`) with validated round + team-name merging (`MergeReport`), individual pairings (`art=2`), round schedules (`art=14`), player history cards (`art=9`), and derived round/team/player schedules.
- **Semantic fidelity:** Multilingual and reordered headers, footer tie-break annotations (`Tie BreakN:` / `WertungN:`), forward-filled shared ranks (`rank_shared`), preserved unknown columns, and strict distinction between missing (`None`/`null`), zero (`"0"`), `unplayed`, `bye`, and `forfeit`.
- **Progressive untrusted-archive safety:** Enforces input size, ZIP entry count, per-entry and aggregate actual decompressed bytes, compression ratio (defeating zip bombs before allocation), CRC-32 and local/central header consistency, path traversal and duplicate entry rejection, forbidden `<!DOCTYPE>`/DTD, XML depth/events, row/column/sparse-index (`XFD1`) caps, and cell-byte limits. Never decompresses embedded flag images or evaluates formulas/macros.
- **Pure boundaries:** Core parsing never performs HTTP requests or caching. Optional network-free helpers validate allowlisted Chess-results URLs and classify HTML `"Record not found"` responses as `ErrorCode::NotPublished`.

## Preview: room-derived tables (0.2.0 development branch)

When a live Chess.com room exposes participants and games rather than official standings, the new pure room API derives **provisional** scores and pairings. It shares the existing versioned table DTOs and support for explicit unknowns without claiming that the provider supplied an official ranking. Transport, authentication, live streams and caching remain the host application's responsibility.

```rust
use plyresults::room::{derive_chesscom_room, derive_chesscom_room_core, ChessComRoom, RoomLimits};
let room = ChessComRoom::default(); // Caller supplies provider facts.
let lean = derive_chesscom_room_core(&room, &RoomLimits::default())?;
let full = derive_chesscom_room(&room, &RoomLimits::default())?;
assert!(!lean.derivation.authoritative);
# Ok::<(), plyresults::PlyResultsError>(())
```

The optional `room-json` feature accepts bounded UTF-8 JSON bytes, either flat or a nested `room` envelope. The generated Node/Web WASM methods `deriveChessComRoomCore(bytes, limits)` and `deriveChessComRoom(bytes, limits)` use the same Rust core; the lean method avoids extra roster and schedule allocations. **These methods are not available in published 0.1.0.** See [room source admission and qualification](docs/CHESSCOM_ROOM_PROVENANCE.md) and [0.2.0 XLSX competitive qualification evidence](docs/qualification/plyresults-020/RECEIPT.md).

## Usage

### Native Rust

```sh
cargo add plyresults@0.1.0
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

The released 0.1.0 XLSX API is available with `npm install plyresults@0.1.0`.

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

## Benchmarks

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

## License

MIT — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Chess-results and other provider names identify intended input formats only, not affiliation or endorsement.
