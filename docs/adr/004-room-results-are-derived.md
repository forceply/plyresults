# ADR-004: Chess.com room outputs are explicitly derived

**Status:** Proposed for 0.2.0, pending release qualification.

PlyResults may derive useful current standings from caller-provided live room facts, but must never represent these as official rankings. The app owns fetching, authentication, caches, subscriptions and move streams. Published identifiers are preferred over display-name joins; ambiguous or missing identities and rounds are diagnosed, and unknown scoring or incomplete team matches never gain invented match points. The lean standings/pairings API and full supplemental roster/schedule API are two projections of a single semantic core. Correctness and explicit source limits take priority over performance; equivalent legacy comparisons and richer-contract costs are measured separately. No third-party room capture is admitted for public redistribution without separate rights review.
