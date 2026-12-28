First native Rust release of PlyResults, a standalone MIT parser for Chess-results OOXML exports.

- Typed standings, starting lists, individual and team pairings, board pairings, player history and round schedules.
- Multilingual, bilingual team layouts and annotated tie-breaks, stable additional-column identities, and explicit missing/unplayed/bye/forfeit semantics.
- Progressive ZIP/XML resource bounds, exact native/WASM semantic parity on admitted synthetic fixtures, and independent local-only provider reference qualification.
- MSRV Rust 1.88; no network, filesystem, UI or application-framework dependency in the core.

Install the verified native crate with `cargo add plyresults@0.1.0`. The npm WASM package is built from the same Rust source; registry publication is a separate stage and not implied by this native release.

See the coverage matrix, provenance receipt and changelog for supported shapes and limitations. No universal performance superiority is claimed.
