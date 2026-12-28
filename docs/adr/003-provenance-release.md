# ADR-003: Provenance, parity and release admission

Status: Implemented for the independent 0.1.0 native release candidate.

Only owner-authored reusable parsing logic from owner-controlled private baseline revision `e372b3f419c9f2eb4132b5adfd6c05c9f33bce72` was admitted under MIT after file-level authorship review; application wrappers and private fixtures were excluded from the public tree. Competitor research (`docs/PROVENANCE_AND_COMPARISONS.md`) separates verified permissive references (`markjonleonard/chess-results`, `calamine`, `exceljs`) from unlicensed projects (`paul2t/chess-results`, `Guigomes/xadrez-br-cron`, black-box metadata only).

The Rust crate is admitted for crates.io only (`publish = ["crates-io"]`); native publication is tag-gated and requires qualified archive parity and a configured registry credential. The npm package is independently manual-gated by a version-specific confirmation, matching native registry receipt, and configured `NPM_TOKEN`; enabling package packing does not authorize automatic npm publication. The non-publishing rehearsal validates both clean consumers and archive checksums and has no registry publishing permissions. Separate owner approval and independent qualification are required for exact release candidates. Downstream consumer migrations remain independently qualified.
