## Why

Chess tournament results are often published as spreadsheets or loosely structured tables. Tournament software needs semantic interpretation of standings, pairing and schedule fields, not merely arbitrary spreadsheet cells. A single independent Rust parser with generated WASM interfaces avoids duplicate logic, inconsistent results and unsafe imports across platforms. Existing owner-controlled parsing behavior provides a candidate foundation, subject to independent source/provenance admission before any public import. No parser is included in this scaffold.

## What Changes

- Admit and extract only authorized reusable parser logic under MIT. Stabilize pure typed table parsing and progressive resource bounds, explicit errors and versioned data types.
- Qualify supported individual/team standings, starting rankings, pairings, board matches, player/team schedule cases; retain rich semantics, unknown columns and source/context without inventing missing data.
- Provide native Rust and generated WASM/TypeScript package interfaces from one core; no duplicated TS parser, network or application framework dependency. Host fetch/cache optional and separate.
- Compare independently with original behavior, official published/admitted input and relevant competing parsers, record limits, resource metrics and exact package provenance.

## Capabilities

### New Capabilities

- `tournament-results-parser`: Pure bounded Rust spreadsheet/tournament parsing with generated equivalent WASM interface, typed output, deterministic resource/semantic qualification and explicit provider boundaries.

### Modified Capabilities

None.

## Impact

Initial standalone `plyresults` crate and future `plyresults` npm package; no production integration, source extraction, public release or package publishing until their respective reviewed gates. No full spreadsheet engine, arbitrary HTML scraping, automatic provider downloads, user accounts, UI, live broadcast/move/PGN parser, federation ranking prediction, or claim of general Swiss pairing generation.
