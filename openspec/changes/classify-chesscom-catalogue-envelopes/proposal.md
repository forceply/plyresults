# Classify caller-supplied Chess.com catalogue envelopes

## Why

Consumers need to distinguish an index/collection of tournament rooms from a room containing actual playable rounds. Treating a child room as a round produces invalid navigation and can fabricate tournament completeness. Existing PlyResults room projections own table derivation, not transport or catalogue hierarchy.

## What changes

Add an opt-in pure classifier/projector for one caller-supplied bounded Events envelope: explicit index detail, room detail, and search summary; otherwise unknown. Preserve exact observed metadata and child room references without inventing missing identities, dates, playable rounds, membership or source status. Reject conflicting or malformed evidence, keep absent versus explicitly empty child arrays separate, and offer the same typed result in Rust and generated Node/browser WASM.

## Impact

No change to existing room or official spreadsheet APIs, providers, scoring, acquisition, cache, UI or public support labels. No new dependency, no version bump or release. Native and WASM qualification required before downstream adoption. Synthetic independent structural fixtures only; actual provider index bytes have not been publicly admitted. A private existing cached observation establishes the consumer defect but is not source schema certification.
