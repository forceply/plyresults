# ADR-003: Provenance, parity and release admission

Status: Implemented for 0.1.0 release candidate (publication gates remain closed pending owner authorization).

Only owner-authored reusable parsing logic from owner-controlled private baseline revision `e372b3f419c9f2eb4132b5adfd6c05c9f33bce72` was admitted under MIT after file-level authorship review; application wrappers and private fixtures were excluded from the public tree. Competitor research (`docs/PROVENANCE_AND_COMPARISONS.md`) separates verified permissive references (`markjonleonard/chess-results`, `calamine`, `exceljs`) from unlicensed projects (`paul2t/chess-results`, `Guigomes/xadrez-br-cron`, black-box metadata only).

Release gates remain closed (`publish = false` in `Cargo.toml`, `"private": true` in `package.json`). Reproducible `.crate` and `.tgz` archives are verified locally and in non-publishing CI rehearsal workflows; tagging, crates.io/npm publication, and downstream consumer migrations require explicit separate owner approval.
