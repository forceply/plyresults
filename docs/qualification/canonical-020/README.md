# Canonical tournament model 0.2 — local qualification

**Disposition:** local implementation and semantic qualification PASS; hosted final-head CI/rehearsal/competitive qualification and owner release decision still required. Published versions, fallback PR #5, and experimental PR #4 are untouched. No provider fetch, live compatibility claim, tag, publish or application migration.

## Contract and correctness

- Existing XLSX decoder/parser/types (`src/xlsx.rs`, `src/parser.rs`, `src/types.rs`) byte-identical to stable fallback `3749cb246741d87bf6945a38728d8e09a33a677d`. Additive URL helper correction accepts `lan=0` only: two existing authorized actual XLSX+HTML captures use that exact query, both HTTP 200, valid ZIP; invalid/negative/contradictory selectors remain rejected. No source identities fabricated.
- Old native 20 tests + room 9 synthetic regressions + canonical 6 (35 total), strict Clippy/fmt/rustdoc, Native==Node==Web WASM 58 legacy + 59 canonical same-output/error checks; strict OpenSpec 3/3. Web wrapper parity locally runs in Node's JS realm; separate real-browser Chromium/Firefox/WebKit job on public CI, not claimed complete locally.
- All 25 authorized local workbook/HTML hashes match, original baseline legacy DTOs exactly equal, 25/25 rich extension and lean/rich semantic view equal, 18,786 directly verified canonical field/shape assertions across seven shape kinds. All 25 context references accepted including two lan=0; aggregate only (`final/private-aggregate.json`). Existing independent provider table/HTML evidence remains immutable in earlier qualification receipt. No personal rows or provider bytes copied into public repo.
- Experimental room derivation uses the admitted original Rust core of `3d90b3c22174c12d624dca7cd109140b0a3e439b`; provider support is **Experimental**, synthetic evidence only, no actual authorized live ingestion. Same primitives as Verified XLSX, no duplicate TS parser. Raw observations opt-in; selected views skip unrequested underlying pairing rows; default no observed game duplicate. Explicit scalar wire omission means Missing only, Rust restores via serde, TS optional facts + `factOrMissing`; Unknown/N/A/Value and array slots preserved. Future providers Planned only.

## Timing methodology

Linux x86_64, Intel Xeon E5-1620 v2 @3.70GHz; Rust 1.97.1, release `opt-level=s`, LTO, one codegen unit. Node 24.13.0, wasm-bindgen 0.2.131. Same synthetic XLSX inputs 41/500/5000 rows, original deterministic room input 64/512/2500 anonymous participants (256/2560/12500 games). Exact input-byte and SHA256 manifest. Three warmups and 21 timed trials with rotated lane order; raw series and p50/p95, native allocations (separate instrumentation pass, requested bytes, peak incremental live and retained allocated bytes—not process RSS). Native timed owned parse/projection, serialization excluded; Node WASM includes serde JSON and JavaScript JSON parse plus separate cold import/init. Rich and lean canonical views have exact same shared facts; full observations opt-in and selected standings have equal overlapping data. More output work is explicitly distinct from equal-work regressions. Existing competitive CI compares old APIs to 0.1 registry and generic decoders separately.

| XLSX rows | Native old p50 | Native lean p50 | WASM old p50 | WASM lean p50 | Lean wire output |
|---:|---:|---:|---:|---:|---:|
| 41 | 0.460 ms | 0.485 ms | 1.134 ms | 1.795 ms | 39,253 B |
| 500 | 4.758 ms | 5.051 ms | 10.532 ms | 18.096 ms | 471,242 B |
| 5,000 | 47.483 ms | 50.088 ms | 106.846 ms | 183.077 ms | 4,715,614 B |

Native lean peak allocated bytes **equal old decoder** on these three XLSX inputs (65,395 / 493,363 / 6,567,120), no full legacy table clone. Canonical typed output necessarily adds allocations for semantic score state/normalization and more JSON. WASM overhead on large full table is material and disclosed; native remains preferred for bulk. Legacy functions unchanged and do not pay projection costs. Canonical rich is optional, maximum exact original table preservation, not normal default; full raw numbers are present in `final/`.

| Synthetic room players | Native old full | Native canonical default | Native selected standings | WASM canonical default | WASM selected standings |
|---:|---:|---:|---:|---:|---:|
| 64 | 0.668 ms | 0.749 ms | 0.621 ms | 5.161 ms | 1.901 ms |
| 512 | 6.912 ms | 7.576 ms | 6.319 ms | 45.409 ms | 14.837 ms |
| 2,500 | 34.141 ms | 39.503 ms | 30.832 ms | 222.470 ms | 72.596 ms |

Different contract: selected standings is intentionally less work, not a full-output superiority claim. Largest selected room native alloc/realloc calls 125,518 vs old full 188,610; peak tracked live 15.8 MB vs 21.2 MB. Default full derived views (no observations) 9.09 MB JSON, 222.47 ms WASM; full explicit observations 18.43 MB JSON, 386.64 ms WASM; rich exact provider DTO + observed 30.52 MB, 550.83 ms WASM. Initial unoptimized full-observations experiment (34.23 MB, 671.24 ms WASM) is retained in `initial/`; compact equal-overlapping-output wire reduction ~46.1% and timing lower, but initial worktree changed later in unrelated URL validation and round identity refinements, so not a release artifact or strict source-level A/B claim. The selected 2,500-player result is only 1.63 MB and 72.6 ms WASM. Typical 64-player standings 42,953 bytes and 1.9 ms WASM; user can request only needed views. Typed legacy room method benchmark is native only; no production legacy room JS API was shipped, so no bogus old-WASM room comparator. Room timings and data are synthetic, not actual provider service latency.

Final WASM artifact 1,036,986 B / 284,304 B gzip, SHA256 `f3816a99fad51db8c220874920e6d872f0b8c6a79f7542d2c9090d11c9c1368f`. New experimental room module and canonical exports increase package size; no additional application/framework/network dependency, Rust chrono/num-traits admission carried from experimental prototype; npm runtime dependencies remain zero.

Reproduce (scratch output, no provider fetch): `python qualification/generate_synthetic.py /tmp/synthetic`; `python qualification/generate_canonical_rooms.py /tmp/rooms`; `cargo build --locked --release --features room-json --example canonical_bench`; `npm run build:wasm`; `target/release/examples/canonical_bench xlsx /tmp/synthetic/standings-5000.xlsx 21`; `node scripts/benchmark-canonical.mjs room /tmp/rooms/room-2500.json 21`. Existing provider captures are not public; authorized local operator can reproduce aggregate via `qualification/canonical_private_parity.py` with manifest and exact baseline/candidate oracle paths. No data acquisition implied.

### Independent cold process RSS

Single-lane new process includes startup, parse/projection and full output JSON serialization; Linux `RUSAGE_CHILDREN.ru_maxrss` per fresh measuring process, not attributed WASM heap. 5,000-row XLSX old/lean/rich native peak 11,704 /20,260 /25,904 KiB, Node 74,172 /108,864 /115,652 KiB. Largest room native old full / default / full observations / selected standings / rich = 27,460 /40,060 /60,380 /19,984 /80,872 KiB; Node default / full observations / selected standings / rich = 149,992 /223,352 /94,600 /267,576 KiB. Explicitly richer full output consumes more memory; selected views avoid unnecessary output. Raw `final/process-rss.json`; reproduce via `qualification/canonical_rss.py --native target/release/examples/canonical_bench --xlsx /tmp/synthetic/standings-5000.xlsx --room /tmp/rooms/room-2500.json --output /tmp/rss.json`.
