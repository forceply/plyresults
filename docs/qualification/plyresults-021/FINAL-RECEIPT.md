# PlyResults 0.2.1 release receipt — 2026-12-29

Published release: [v0.2.1](https://github.com/forceply/plyresults/releases/tag/v0.2.1) at bc60ee0c03f0edae672689d5f99cb376c35f3816. Its runtime, tests, fixtures, WASM bindings, and qualification programs are unchanged from closed-gate candidate 3e4dab4efa4fb2bd23a42db788e9dd043c0cb38f.

## Actual publication

| Surface | Verification |
| --- | --- |
| [crates.io 0.2.1](https://crates.io/crates/plyresults/0.2.1) | Native publish workflow [52419769062](https://github.com/forceply/plyresults/actions/runs/52419769062) successful. Non-yanked sparse index and canonical registry archive match the hosted rehearse/preflight and GitHub release bytes. SHA-256 1b8d8698dba43098c62037a0bf0ee644275a1f96ce5c5ead2a65db2eca9e9cd3. Fresh independent registry-only consumer with exact lock checksum validated XLSX and partial API. |
| [npm 0.2.1](https://www.npmjs.com/package/plyresults/v/0.2.1) | Separate npm publish workflow [52420099480](https://github.com/forceply/plyresults/actions/runs/52420099480) successful. Canonical archive SHA-256 334361aa3a7fa8e80dd3f15a7d519858a129f999bc95e4257e4cb8e1d7fc4c6a; SRI sha512-Cq8t//0Zg5ZVLKqsMzY3+/rjX5IDUnE42+qRZuHk+YQOn6R6vy8EtKCeq9CB6j62ZZU+guL0CHG+aeoB6YYLDA==. Fresh normal registry install and clean Node/Web consumers validated XLSX and both explicit partial identity scopes. |
| WASM | SHA-256 fd6833cbee30007e44614baf9c019cab291508166859f25e27441e144c887c22; 939,508 bytes raw, 320,261 gzip. Byte-identical across closed and open qualification. |

Gate-open [rehearsal 52417338360](https://github.com/forceply/plyresults/actions/runs/52417338360) and [native dry-run 52417342386](https://github.com/forceply/plyresults/actions/runs/52417342386) passed. Both package archives match local, hosted and registry artifacts; no change to the release tag.

## Bounded acceptance disposition (owner-approved)

Closed-gate [CI 52414971473](https://github.com/forceply/plyresults/actions/runs/52414971473), [rehearsal 52414971493](https://github.com/forceply/plyresults/actions/runs/52414971493) and [competitive qualification 52414971522](https://github.com/forceply/plyresults/actions/runs/52414971522) passed. The runtime's macOS tests actually ran and passed. Gate-open [CI 52417340745](https://github.com/forceply/plyresults/actions/runs/52417340745) passed Linux, Windows, MSRV and WASM/Chromium/Firefox/WebKit. Its macOS job 162144210164 cancelled in allocation queue, with no runner and no executed steps. This is not a reported test success, nor an executed test failure.

The two reruns of the metadata-only [competitive run 52417340618](https://github.com/forceply/plyresults/actions/runs/52417340618) failed the historical 0.1.0 short-tail screen, with exact outputs preserved and identical candidate WASM bytes:

- Attempt 1: native green; WASM 41-row standings p95 candidate/baseline 1.24743 and 1.24662 on bounded repeat.
- Attempt 2: native 41-row standings p95 1.22947 initial, cleared on repeat; WASM 41-row decode p95 1.13553 then 1.06975, and novel 41-row standings p95 1.14935 on repeat.

These failed aggregate gates are not relabeled green. Independent same-work A/A/B against **actual published 0.2.0** (official npm SRI and crate registry verified) on the identical 41-row workbook and exact output clarified current-release risk. Public synthetic raw receipts are in current-baseline-tail/, with 14 randomized blocks ×15 calls after 12 warmups and 21 blocks ×60 after 40 warmups. Node/WASM decode p95 representative repeat 1.070/1.080/0.949ms and 0.878/0.766/0.771ms for A/A/B; standings 1.472/1.482/1.494 and 0.933/0.898/0.894ms. Medians approximately unchanged. Separate native 63 rotated blocks ×30 calls: decode p50 0.3354/0.3346/0.3353ms, p95 0.3687/0.4001/0.3709; standings p50 0.3727/0.3734/0.3736, p95 0.4183/0.4179/0.3933ms. Exact full outputs in all comparisons. This points to short-tail variability in the older comparison rather than a material regression against the predecessor; no new performance-superiority claim is inferred.

The owner explicitly approved these bounded historical timing and metadata-only runner-allocation exceptions on 2026-12-29. All actual correctness and archive/consumer gates passed. No general waiver, provider-status promotion, or future release approval is implied.

## Scope

0.2.1 improves only the existing experimental caller-supplied room adapter. No network acquisition, live provider certification or official ranking claim. Existing verified Chess-results and strict room behavior remain unchanged. Consumer migrations require separate application-level admission.
