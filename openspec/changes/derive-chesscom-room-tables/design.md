## Decisions

- Provider room projection is a typed serde DTO with optional results, participant identifiers, affiliation, board/table and round references, and metadata only. JSON bytes have a pre-parse cap; typed projection has explicit game/player/round/string bounds. No network access, positions, moves or clock data.
- Use stable FIDE ID or username, not display name, as identity. Ambiguous missing identities or conflicting duplicate game IDs are explicit errors rather than merged players. Preserve distinct display-name collisions.
- Prefer exact unique round identifiers/slugs; no duplicate assignment. Unknown/missing round references are retained as an explicit unresolved group and diagnostic, not silently invented.
- Derived standings are current observed results, never authoritative ranks. Standard 1/½/0 individual scoring and Sonneborn-Berger/wins sorting are labeled calculations. Starting ranking by rating is a suggestion, not an invented official seed. Team match points awarded only when all observed boards are scored and a completion indication is known; partial totals and unknown rules stay explicit.
- Use existing StandingRow, StartingListRow, IndividualPairingsTable, PairingsTable, RoundScheduleTable and typed statuses. Distinguish unplayed, bye, forfeit and unsupported result literals; never fabricate points for unknown values. Retain row/round order deterministically.
- Reusable provider code is pure original MIT, not an application extraction of network/PGN logic. Consumer retains retrieval/cache/subscriptions, adapts view only after published dependency exists.

## Verification

Synthetic fixtures exercise individuals, teams, color alternation, name collision, duplicate/missing IDs, ambiguous round membership, partial results, unknown scoring, explicit forfeits and byes, missing metadata, resource caps, deterministic cross-runtime output. Compare local approved real public room captures with legacy calculations on equivalent cases, disclose intentional differences; do not redistribute captures. Preserve existing XLSX CI, MSRV and package rehearsal.
