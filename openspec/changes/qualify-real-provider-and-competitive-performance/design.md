## Baseline and provenance

Published native and npm 0.1.0 tag peels to
ae38f13905d5753a4d4859d91280891ea1c8c83e. Published native archive SHA-256
e204a3a8c0077627b766d1a9f1bda7b129a6c947be3581d4ebba49a742d6f00e;
npm tarball SHA-256 54595910796ff9266e4a79fc8e1b37c343bc8d171a0f068e9eb615f7854c9425.
Isolated consumers pin the exact registry release with Cargo/npm locks,
not a convenient mutable checkout. Maintain separate 0.2.0 candidate
consumer with exact branch SHA and run against the same inputs.

Independently audited existing private 25-case receipt: 2,088 selected
checks, zero differences, 7 MIT Python views/308 rows. Receipt hash
ea19d5bd80ffe65584321b47de5bb5b56ff477feacb22f21e55edf53b2e61ad7.
This is evidence of selected facts, not full source records or CI fixtures.
The prior public comparator command was availability metadata only; no
raw comparative timing artifacts or persistent executable benchmark
could be verified in the public tree. Do not inflate this evidence.

## Source and fixture admission

- Public offline CI always uses only original deterministic synthetic or
  independently approved redistributable material, with byte SHA-256 and
  expected output. No official HTML/XLSX captured bytes or person-level
  records enter public history, generated package, CI logs or artifacts.
- Real provider manifest may identify a public adult competition, exact
  views, date, raw checksums and normalized complete scoped fact hashes
  without personal rows. Raw captures and normalized rows are private
  restricted-directory data; local/ephemeral workflow only. Manual network
  checks use explicit public provider URL and rate limit, no credentials,
  no unauthorized republishing. Do not select youth events. No bulk crawling.
- Changes in official semantic hash/row count are upstream drift with a
  failed qualification requiring independent re-admission, not automatic
  expectation replacement. Raw container/HTML byte drift with unchanged
  independently normalized facts is explicitly reported; new XLSX mismatch
  on changed source needs independent adjudication. Offline private replay
  requires exact recorded byte hashes; no unreviewed fixture updates.
- Initial verified case: official FIDE World Rapid 2026 final published
  views, 228 starting rows, 228 final standings, 119 final-round pairings,
  exact explicit columns and digest. Normalize only whitespace/NFC and
  equivalent decimal syntax; provider 'not paired' is None only if
  opponent ID absent, and known footnote marker stays represented.
  Do not silently omit published rows or equate missing and zero.
  Further local/private cases cover teams, languages, schedules, histories,
  and differing shapes; no broad support claim from this one sample.

## Black-box comparator and equivalent contracts

MIT Python chess-results 0.2.0 at commit
2e5aeea33b7295332a1e0ea7ef9229d711d615a7 uses saved HTML parse APIs for
starting ranks and round pairings, and returns marker independently.
Compare same logical fields vs XLSX and independently extracted HTML;
explicitly do not claim equivalent byte throughput. Record separate
retrieval and warm parse times. Where a competitor exposes only a subset
(e.g. R closing rank lacks explicit printed rank), report exact overlap
and omission, never infer missing data. R chessResults CRAN 2026.08.27
GPL>=3 requires R>=4.6.0; public documentation exposes
chess_results(id,user_agent) retrieving all tournament tables. Invoke only
published API in isolated external Rscript, hash-verify package
0a739cf1ec4b16da319d594e69d261c742752ee8d1b5f72ad7b53a75a9468ffb.
No source inspection, copying, linking, monkey-patching, or bypassing its
network semantics; no GPL code in library. Its timer includes retrieval
and processing of more tables; mark noncomparable to parse-only. Capture
actual dependency version closure, lock exact versions after hosted pilot;
the attempted fixed-day public snapshot endpoint returned 404, so this
first pilot installs CRAN dependency versions and records them. If R
fails, report concrete failure/nonpassing result; do not count skipped.
Official provider can drift mid-R fetch: before/after known HTML/XLSX
semantic hashes must match, otherwise report upstream drift.

Calamine=0.41.0 and ExcelJS=4.4.0 exact versions, same deterministic
synthetic 41/500/5000-row XLSX files and full cell-grid equality before
timing claims. Separate full-semantic native/WASM vs decode-only generic
readers. Require native/WASM exact DTO equality. Pin toolchains/dependency
closures, 7 randomized interleaved process pairs on same host, warmups and
per-run raw observations; process start/setup/run reported separately
from warm timer, no mislabeled cold-only comparison. Record native
allocator calls/reallocs and requested bytes, peak RSS (Linux VmHWM),
JS process RSS/heap and WASM init/payload size, explicit metric coverage.
Allocator harness measures parse+JSON DTO construction (not pure parser
allocations alone), separate sampling/profile with allocator instrumentation
off; allocation-count instrumentation can perturb timing, report that
fact and use noninstrumented performance for final comparisons. User
runtime uses no instrumentation. Never claim zero allocation for a
newly owned variable-size DTO; aim zero unnecessary temporary churn in
caller-provided reusable buffers and hot loops, with measured budgets.

## 0.2.0 optimization plan

1. Profile release 0.1.0 and candidate on same synthetic and locally
   approved real files. Attribute ZIP inflate and CRC, XML event parsing,
   shared-string interning, grid/staging allocations, normalized header
   detection and repeated string copies, semantic DTO creation and
   JS/WASM serialization. Measure peak live bytes as well as requested
   allocation bytes/calls; no opt based on intuition.
2. Inspect `src/xlsx.rs` progressive decompression and XML row/cell
   assembly. Reuse input/output and event buffers where safe, avoid
   temporary copied strings/rich text, reuse shared-string references
   via borrowed indices internally, reserve using bounded evidence only
   (untrusted ZIP sizes never authorize huge allocations), avoid repeated
   traversal or redundant UTF-8 validation. Review existing progressive
   limits, zero unsafe code, and reject malformed/over-limit cases before
   allocation. No security/CRC/rejection tradeoff or unbounded expansion.
3. Coordinate `src/parser.rs` changes with provider agent; analyze
   repeated header string normalization, unnecessary grid materialization,
   repeated scans/row allocations. Consider stream/classification
   visitor or caller-owned scratch API only if real measurements show
   major benefit and exact current output parity; avoid parallel parser
   or schema fork. Native & WASM must share logic. Independent native and
   browser/WASM size/performance tests (including cold init and 5000 rows)
   separate JavaScript object/JSON boundary overhead.
4. Release candidate objective: no confirmed regression on any qualified
   0.1.0 correctness/semantic/security or timing/memory case; demonstrate
   useful speedup vs 0.1.0 and strive to beat same-output Calamine/ExcelJS
   where possible. Screen p95 +5%, peak RSS +10%; allocation count
   reductions without larger peak live memory where applicable.
   Retest noisy failures, disclose remaining unfavorable cells/tradeoffs
   with cause and owner disposition, no arbitrary absolute fastest claim.
   Full existing native/WASM/MSRV/3 OS/consumer CI and malformed inputs,
   no release until owner approval. Integrate provider expansion and this
   work into one final qualified 0.2.0 branch.
