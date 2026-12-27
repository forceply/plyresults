# ADR-001: One Rust core, generated web bindings

Status: planned design, awaiting implementation qualification.

Use one native MIT Rust crate with optional WASM binding feature and generated package name `plyresults` for TypeScript/JavaScript. Generate typed bindings from the same DTO/validation core; no independently maintained TS parser. Keep target-specific adapters outside semantics; plain byte slices/typed outputs on native and Uint8Array on the web. No Tauri, Next.js or app dependencies. Validate same-fixture native/WASM results and error codes exactly, generated types and package consumers on published MSRV and supported browser/Node platforms. Choose binding tooling and package layout only after reproducible source, size, startup and runtime evidence; no actual generated package claimed in scaffold.
