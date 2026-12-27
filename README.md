<div align="center">

# PlyResults

**Chess tournament results, ready to use.**

[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE) [![CI](https://github.com/forceply/plyresults/actions/workflows/ci.yml/badge.svg)](https://github.com/forceply/plyresults/actions/workflows/ci.yml)

</div>

PlyResults is an independent ForcePly project for turning tournament standings, rankings, pairings and schedules into typed, predictable data. The planned native Rust library and generated WebAssembly/TypeScript bindings will share one parser, so desktop applications and web services can interpret the same tournament consistently.

**Status: design and initial scaffold.** There is no supported parser API, validated output, package publication, or performance claim yet. See the [implementation proposal](openspec/changes/extract-and-qualify-tournament-results-parser/proposal.md).

## Planned capabilities

- Recognize individual and team tournament tables, semantic column labels and annotated tie-break criteria, including ties and sparse/language-varying exports.
- Parse standings, starting rankings, round/team/board pairings, and supported player/team schedules from admitted tournament spreadsheet exports, initially Chess-results XLSX.
- Return typed results and actionable, distinct errors for unavailable, malformed, unsupported or resource-limited input; never fabricate data.
- Keep parsing host-independent, deterministic and bounded. Network access, refreshing, authentication, caching and rendering are separate concerns.
- Provide generated Rust-backed WASM/TypeScript interfaces for JavaScript applications without a second parser.

## Development

Rust 1.88 is the proposed minimum (verified scaffold CI); Node 22 is used for WASM smoke checks. Package publication is disabled until independent qualification and owner approval.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
npm test
openspec validate --all --strict
```

The WASM smoke validates and instantiates the empty scaffold artifact only; it does not demonstrate parsing support. Read [AGENTS.md](AGENTS.md), [architecture decisions](docs/adr/README.md), and [contributing](CONTRIBUTING.md).

## ForcePly ecosystem

Built as an independent reusable library in the [ForcePly ecosystem](https://github.com/forceply). See [forceply.com](https://forceply.com) for released libraries. Tournament structure is separate from game rules, PGN interchange and chess database formats. No dependency on any application or database driver is required by this project's design.

## License

MIT. Any admitted third-party component retains its original license and attribution. Chess-results and other provider names identify intended input sources, not affiliation or endorsement; data rights and provider access conditions remain separate from this library's license.
