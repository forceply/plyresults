## Why

PlyResults 0.2.0 provides a strict, bounded experimental caller-supplied room contract. Independent synthetic adoption probes show that ambiguous round links, conflicting repeated game identities, self-pairings and same-team boards can reject an entire observation. Strict refusal is appropriate for callers requiring a coherent result, but real-time consumers need to preserve independently established observations when another fragment is incomplete or conflicting. They also need lower-cost typed projections and an explicit distinction between a provisional display seed, a provider-published pairing number, board scores and completed team match points.

## What changes

- Add an explicitly opt-in observation mode for bounded partial room inputs; keep strict 0.2 behavior and errors unchanged.
- Return attributable conflict diagnostics and clearly partial coverage without guessing, merging identities, dropping facts silently or inventing final match points. Preserve raw source observations separately from derived tables.
- Support a typed borrowing/visitor or reusable-buffer input path where measured to reduce caller projection allocation. No parallel parser, no mandatory JSON roundtrip.
- Establish independently tested normalized display contracts (source round labels/ordering, published versus provisional seed, result rendering, correct home/away color and team identity, score availability).
- Qualify exact native/WASM/Node/browser results, adversarial and live-update sequences, resource bounds, profile allocation and paired equivalent-output performance. Preserve Verified / Experimental / Planned distinctions.

## Capabilities

### New capabilities
- room-observation-admission: strict and optional partial observation derivation with explicit provenance and efficient typed input.

## Impact

Additive proposal against actual released 0.2.0 source 2989b014bfd59067f9e2944128556be65c162f5c. Chess.com remains Experimental; no transport/API scraping, provider endorsement, live compatibility or new release claimed. Existing strict callers and verified Chess-results XLSX remain unchanged. No production implementation or publication is authorized by this proposal.
