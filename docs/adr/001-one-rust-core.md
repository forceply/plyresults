# ADR-001: One Rust core, generated web bindings

Status: Implemented for 0.1.0 release candidate (awaiting explicit owner publication sign-off).

Use one native MIT Rust crate (`plyresults`) with an optional `wasm` feature (`wasm-bindgen 0.2.131`) and generated npm package `plyresults` for TypeScript/JavaScript. Generate typed bindings and ESM entrypoints (`pkg/node.js`, `pkg/web.js`, `pkg/index.d.ts`, `pkg/plyresults_bg.wasm`) from the exact same Rust DTO/validation core; no independently maintained TS parser or native Node child process.

Verified in 0.1.0 qualification:
- Native Rust (`rlib`) compiles on Rust 1.88.0 (MSRV) and stable across Linux/macOS/Windows with `#![forbid(unsafe_code)]` and 12 transitive crates (zero optional WASM deps by default).
- Generated npm package has zero npm runtime dependencies (`531.6 KiB` raw / `157.2 KiB` gzipped WASM binary) and passes 40/40 Native == Node WASM == Web WASM output and error parity checks across all 20 admitted fixtures plus 4/4 local private baselines.
- Next.js 15 production server smoke confirms `serverExternalPackages: ["plyresults"]` traces `plyresults_bg.wasm` in `.nft.json` with zero `.next/static` browser leakage.
