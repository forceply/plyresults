# Local non-publishing engineering receipt — catalogue classifier 0.4.0

## Immutable subject
- Published comparison 0.3.0: d5fec9f612db4c1becff357497b258cca4754446.
- Qualified and archived source candidate: 72d797dd0047b52c2f97dbd3a58ffb0f1697c45f; tree 4ae33a63e6ffb8430cc654d9d7f45125581c0662; runtime Rust tree 2c8871056ba19e680bf98deaa667da9fd72c9445; JS tree edc291526adc3ecb512b06626223452ca7849629.
- Linux x64 Intel Xeon E5-1620 v2; Rust 1.97.1 and MSRV 1.88.0; Node 24.13.0 and npm 11.6.2; package-consumer TypeScript 7.0.2.
- Source and package metadata explicitly prohibit publishing. This receipt is not a release or hosted qualification.

## Gates
Strict OpenSpec, formatting, Clippy, documentation, all-feature 87 tests, no-default 44 tests, MSRV 87 tests passed. Native/Node/WASM/Web entrypoint parity: 67 fixture projections across 29 admitted fixtures, 94 canonical cases, cross-realm brand guards, bye/source URL semantics, 30 strict clock cases, partial-room scope/conservation/resource guards, 20 room manifest/scale cases, and 20 new catalogue result/error cases. Native classifier-specific 11 tests cover wrappers, metadata, conflicts, singleton/duplicate references, limits, dates and malformed inputs. The existing no-default test guard is corrected to require the feature whose function the test invokes. No legacy runtime algorithm was changed.

Existing public fixture and synthetic outputs compared against the exact published baseline: 127 byte-identical stdout/stderr/exit cases, including 22 intentional error cases. Aggregate output SHA-256: 21d307c4c0beb4817c3d082c31c5d46d85c40ec34f506b348529985f29ce53a3. The new classifier parses only caller-supplied bytes. Prior aggregate actual-room evidence remains 84 observations / 82 unique / 47,019 occurrences; no actual raw catalogue envelope was available to independently reverify this time. Normalized consumer cache evidence establishes the structural routing defect but is not a raw provider observation. No actual provider identifiers or raw data are included in the new cases. Unknown, unsupported and conflicting are never silently interpreted as individual or playable room. No new provider support tier is claimed.

## Bounded classifier measurement (synthetic; one host, release)
Input generation/verification/serialization excluded; 101 rotated raw-byte samples; allocation recorded separately (incremental peak, not OS memory usage). Skipped nested games/players are not materialized.

| Input | Bytes | p50 ms | p95 ms | Incremental peak B | Retained B |
|---|---:|---:|---:|---:|---:|
| Room metadata |166|0.003114|0.005729|407|47|
| Room plus 25k ignored games / 5k players, nested |3,941,081|5.710417|7.373665|415|47|
| Same large room, flat |3,941,086|5.693470|7.138274|71|51|
| Index with 13 children |1,313|0.032593|0.048602|10,860|4,223|
| Index with 256 children |24,921|0.418187|0.584298|184,472|82,992|

Nested small/large outputs exactly identical; flat preserves same identity except documented explicit type/scope; index identities, order and dates checked. No duplicate whole-envelope parse. This is an isolated structural cost measurement, not a live provider recommendation.

## Legacy timing guard
Same generated 4,516-board team room and 5,000-row XLSX input, exact output tiers, two ABBA/BAAB blocks with 21 warm samples/process. All eight lanes repeat identical allocation count/requested/peak/retained and output bytes between old/new. Ratios are median old/new (higher is faster), descriptive only, no assertion of inferential significance. Room p50 0.969–0.993 (same-arm repeat spans 4.8–7.5%), p95 0.988–1.062. XLSX p50 1.002–1.004, p95 legacy 1.003 / canonical lean 0.868 / rich 0.971. Lean p95 nominally ~15.2% higher with 30% same-new-arm span. Do not claim unconditional zero performance regression. 

A single bounded XLSX-only repetition used the same compiled old/new executables, same 5,000-row file and exact old/new canonical output, two ABBA/BAAB blocks of 31 warm samples per process. Old/new p50 ratios 1.086 legacy, 1.075 lean, 1.079 rich; p95 1.051 legacy, 1.035 lean, 1.131 rich. The first tail signal was not reproduced. Old same-arm p50 maximum/minimum 1.15–1.17, new 1.046–1.049; p95 spans 1.10–1.30. No demonstrated persistent material XLSX regression or claim of speedup. Raw timings for both runs retained.

## Package rehearsal
Cargo package verified offline; 39 files, 147,444 bytes, SHA-256 6528682b82d000ecf5f26cd3fc0906d457bf0a03d9aa3186c811746554ef8e74. Packaged VCS information exact source commit and clean tree; all included source/docs/license bytes verified. Fresh external unpacked crate consumer with room-json passed old XLSX plus new index/room classification.

npm pack (ignore scripts) 25 files, 437,898 bytes, SHA-256 b136f9d1e55b1e21f9782a6f92bdbc2b607390fd5c0faf72d2250a90a70235a9. Fresh external offline local install passed old XLSX and new catalogue Node/Web parity, conflicting envelope structured error, strict TypeScript declarations. Installed raw WebAssembly is byte-for-byte identical with the generated 1,124,352 bytes, SHA-256 ba4b509b9a1b720e23d088631aefa6660b42d805ea03bfd26d7f9807630d99e3. Both archives verified safe member paths, no symlink/hardlink or bundled fixtures/node_modules, notices and release scope present. Candidate metadata Cargo publish=false and npm private=true.

All raw records named in this folder are synthetic or direct public fixture aggregate receipts. Archive member digests are in package-manifest.json. Actual archives are retained separately for independent review; archive VCS records refer to the qualified 72d797d source before this evidence-only commit. Full independent hosted native Mac/Linux/Windows + Chromium/Firefox/WebKit qualification, owner signoff and real adopter validation remain pending. Neither existing publication workflow nor package registry was used to release anything.
