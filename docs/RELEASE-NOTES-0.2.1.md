# PlyResults 0.2.1

A robustness patch for the **experimental** Chess.com caller-supplied room adapter, with a conservative partial-observation API alongside the existing strict API.

- Retain the original typed room and account explicitly for every game occurrence. Coalesce identical repeated observations once; quarantine conflicting duplicate IDs, ambiguous round references, invalid self/same-team games, and contradictory team affiliations without discarding independent valid games.
- Allow caller-attested round-local game identity only for independently resolved declared rounds. Room-global identity remains the default. Uncertain identities are never guessed.
- Keep observed board points distinct from final team match points. Withhold affected completion and ranks when coverage is incomplete. Irreparable identity graph and resource-limit errors remain hard errors.
- Expose the same Rust semantic core through the generated Node/WebAssembly and TypeScript partial-room API.

Verified Chess-results XLSX parsing and existing strict room APIs are unchanged. This is not live provider certification or official ranking verification.

Qualification: 44 Rust tests, exact native/Node/Web parity (58 legacy, 59 canonical and 960 selected-view cases), dedicated partial fixtures, real browser checks in Chromium/Firefox/WebKit, Linux/macOS/Windows/MSRV CI, and external Rust/npm archive consumers. The existing strict room benchmark has exact output and allocation parity with 0.2.0 and approximately unchanged timing; the new diagnostic path performs additional work. See [release qualification scope](docs/qualification/plyresults-021/RELEASE-SCOPE.md).

Install: [crates.io](https://crates.io/crates/plyresults/0.2.1) or [npm](https://www.npmjs.com/package/plyresults/v/0.2.1).
