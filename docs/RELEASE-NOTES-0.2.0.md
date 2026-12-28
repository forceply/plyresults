# PlyResults 0.2.0 — candidate release notes

The 0.2.0 Chess-results candidate improves native and WASM tournament spreadsheet processing, preserving the typed 0.1.0 API and pure, bounded parser.

- Optimized shared strings, cell processing, row classification and tie-break handling.
- Exact full DTO parity against published 0.1.0 across 25 authorized official XLSX exports; independent supporting HTML/Python facts and synthetic adversarial regression suite.
- Scoped equal-work local native performance improvements: nine measured cells improve median/p95 against 0.1.0, and three full-grid workloads beat Calamine 0.41.0. Complete standings median improves roughly 20–24%. See the [qualification receipt](https://github.com/forceply/plyresults/blob/v0.2.0/docs/qualification/plyresults-020/RECEIPT.md), including memory tradeoffs and unequal-work limitations.

The Chess.com broadcast-room experimental interface is deliberately excluded from this release scope pending permitted real-room qualification. Existing consuming applications retain their current provider implementation.

**Candidate, not yet released:** native and npm publication remain closed until exact-head hosted qualification, independent review and separate owner approval. Final release must turn both package publication flags on explicitly and requalify its release archives. Rust publishes first; npm must verify the matching native registry archive and independently qualified npm SHA-256. If registry policy requires staged owner approval, respect it and verify registry integrity afterward.
