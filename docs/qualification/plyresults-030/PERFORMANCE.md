# 0.3.0 candidate room performance (local screen, not final hosted gate)

The new identity and lifecycle admission is additional correctness work. The
first matched benchmark showed avoidable regressions. Canonical identity
sidecars are now built only when the canonical caller requests them; legacy
strict/partial table callers avoid the sidecars. The partial graph admission
avoids a second union-find pass only when no multi-key observation can add
an edge, or when an empty-roster strict identity index proves compatibility
and can be reused. The strict index rejects transitive contradictory aliases.
Optional-field validation, username-only linking and exact common-result
tokens use short paths without dropping checks. All public output contracts
and actual capture checks remain gates.

Native matched local benchmark: published 0.2.1 (registry package checksum
`1b8d8698dba43098c62037a0bf0ee644275a1f96ce5c5ead2a65db2eca9e9cd3`)
versus this source. Same compiled consumer, Rust 1.97.1, release opt-level=3,
LTO, alternating A/A/B blocks, 21 blocks, allocation metering separately.
All strict and partial common outputs equal, apart from intentional removal
of the old individual match_points duplication (explicitly checked). Times
are medians in ms; old columns are separate baseline arms.

| Workload | Mode | Old A | Old A' | Candidate | Candidate / old mean |
| --- | --- | ---: | ---: | ---: | ---: |
| Swiss 64 | strict | 0.260 | 0.260 | 0.295 | 1.13× time |
| Swiss 64 | partial | 0.437 | 0.436 | 0.491 | 1.13× |
| Swiss 512 | strict | 2.559 | 2.530 | 2.931 | 1.15× |
| Swiss 512 | partial | 5.581 | 5.597 | 6.609 | 1.18× |
| Swiss 2,500 | strict | 17.784 | 17.551 | 20.814 | 1.18× |
| Swiss 2,500 | partial | 39.457 | 41.026 | 51.564 | 1.28× |
| Team 128 | strict | 7.847 | 7.588 | 7.916 | 1.03× |
| Team 128 | partial | 11.181 | 11.480 | 11.847 | 1.05× |

Raw independent allocation and p95 receipts: [local native measurements](performance-local-native.jsonl). Tail variance was substantial for larger workloads; the two baseline arms expose that variance. Individual allocation *counts* fell slightly, but larger owned observation structs increase retained/requested bytes (for 2,500-player partial, 21.51 → 25.14 MB cumulative requested). This does not establish process RSS. Team allocation counts were essentially unchanged. Further exact hosted paired measurements and owner review remain necessary; these are material latency costs, not a performance win.

The hosted competitive workflow also retains historical released 0.1.0 XLSX
guards and adds exact current released 0.2.1 WASM XLSX comparisons with A/A
calibration. New room timing measures published 0.2.1 against the RC, not
against an unpublished historical or non-equivalent parser. No live provider
retrieval or actual private data enters the timing corpus.

## Local Node WASM room screen
Published npm 0.2.1 exact registry SRI
`sha512-Cq8t//0Zg5ZVLKqsMzY3+/rjX5IDUnE42+qRZuHk+YQOn6R6vy8EtKCeq9CB6j62ZZU+guL0CHG+aeoB6YYLDA==`.
Candidate generated WASM SHA-256
`1e0e7d2be49a8416f494cee08c9d267bc408ea35c801f9bd2040a442d7ec2812`,
1,017,630 bytes, 344,782 gzip. Same partial JSON input, native projection and
JS-owned result; A/A/B alternating 15 blocks; full common output exact
except explicit individual duplicate match-point correction above.

| Workload | Old A median ms | Old A' median ms | Candidate median ms | Candidate / old mean |
| --- | ---: | ---: | ---: | ---: |
| Swiss 64 | 2.790 | 2.781 | 2.864 | 1.03× time |
| Swiss 512 | 26.722 | 26.591 | 27.212 | 1.02× |
| Swiss 2,500 | 147.774 | 138.334 | 144.530 | 1.01× |
| Team 128 | 40.757 | 41.689 | 41.902 | 1.02× |

[Raw paired measurements](performance-local-wasm.jsonl). These small
differences are not a speedup claim; the largest workload lies within its
independent A/A spread. Hosted results remain the final comparison.

All 12 private actual capture hashes were rechecked **after** the
performance changes and 0.3.0 version/capability additions: 16,618
observations, independent points/conservation exact, full native/Node/Web
canonical parity and Node/Web partial parity. No raw data in the receipt.
