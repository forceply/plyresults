## Scope and constraints

Use only caller-owned typed bounded facts. Do not obtain provider network access, infer that a declared round is complete, or reinterpret unavailable identities. Strict mode remains the existing compatibility default. The additional mode, if independently qualified, is explicitly selected by callers who need an observation ledger despite unresolvable parts. It never declares an official ranking; distinguish observed, derived, partial and missing facts.

## Admission design

1. Validate global resource limits and each fact before allocation. Keep hard errors for invalid envelope/limit violations and impossible diagnostic budgets. In partial observation mode, collect immutable source-scoped occurrence descriptors and diagnostics within the same budget. Do not convert a fatal resource error into a partial success.
2. Establish exact source identity where provided. Duplicate exact occurrences may coalesce only under the documented stable key and identical fact contract; conflicting occurrences must remain separate observations and be excluded from scoring until resolved, with explicit affected identity/round diagnostics. Self-pairing and same-team contradiction are quarantined, not scored. Missing identities stay occurrence-scoped; never join solely by display name. Do not flatten revisions or invent IDs.
3. Resolve round links using stable source IDs/slugs under explicit precedence and ambiguity checks. Conflicting links remain unknown, do not choose first match. Keep declared empty rounds, source ordering, labels, unresolved occurrences, and separately identify fallback grouping as derived. Streaming observations across revisions can append or update known source events only under documented revision contract; never erase prior independent caller history.
4. Rank only admissible results; if excluded facts can change rankings, report partial provisional coverage, not definitive ties/ranks. An ordinary 1-0 / 0-1 / draw and explicit unplayed/bye/forfeit require distinct status. Preserve lexical score text and board/table distinction. Correct alternating home/away board colors and affiliations; do not use the White side as an alias for home. Team board points can be known while match points remain missing until completion and rule prerequisites are established. Preserve exact published start number; optional derived display seed is an independent fact, never masquerading as official start number. Provide pure formatting/projection options for canonical score display only, keeping source lexical text unchanged.
5. Preserve 0.2 strict API and outputs unless a separately reviewed correctness bug requires an explicit release change. Partial mode should surface structured bounded diagnostics including category, source occurrence reference and affected view. Avoid adding client-specific schemas or undocumented assumptions.
6. Measure real caller typed-to-typed cost: owned projection plus derive and presentation conversion, as well as native library-only core. Investigate borrowed read-only room/player/game/round views, generic iterators or minimally invasive references, repeated string/key clones, work duplication between selected views, caller-supplied scratch buffers and retention. Preserve WASM wire contract and no unsafe/source-license dependencies. Select API only after profiling and measured benefit, no artificial caller shortcuts.

## Qualification

Use independent synthetic/admitted public fixtures only; no private app source, user captures, identifiers or benchmark details. Cases: duplicate identical/conflicting games, ambiguous ID/slug, unresolved and empty rounds, same names with distinct identities, missing identities, self/same-team contradictions, board color alternation, unmatched expected team boards and incomplete score, zero/missing rating, localized draw spelling, byes/forfeits, unusual round labels, partial live updates and declared scope. Compare exact normalized output against independently derived expected facts; no parity via dropping differences. Strict old APIs remain exact; new mode has separate expectation oracle. Fair performance: same output contract and whole typed caller path, p50/p95, allocation count/bytes/peak and RSS, cold/warm, A/A calibration, native x64/ARM and Node/browser, 64/512/2,500+ participant and 12,500+ game representative shapes; separately label non-equivalent diagnostic timings. Validate resource failure and cancellation feasibility, no unbounded diagnostic accumulation. Retain existing official XLSX oracle/competitive gates and clean package qualification. Experimental status stays until lawful representative real provider fixtures and independently reviewed parity support promotion.

## Implemented patch boundary

The typed single-observation API owns its input and returns it separately from
derived tables. Source occurrence ordinals are zero-based; accepted includes
coalesced repeated observations, while the scoring core receives one copy of each
admissible identical game. Default identity scope remains room-global. Explicit
ResolvedRound scope is a caller assertion and applies only to independently
resolved declared round identifiers, not guessed round labels. Mixed resolved
and unresolved repeated IDs remain conflicting. Partial team affiliation uses
independent roster and game-local evidence and suppresses final match results
for affected rounds; unknown origin may suppress all round completion. Rankings
are withheld when excluded facts affect coverage. The existing strict mode is
unchanged. The patch is snapshot-only: cross-revision persistence, selected views
for partial observations, peak/RSS profiling, actual live provider promotion,
and consumer migration are not claimed by this change.
