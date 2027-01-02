# PlyResults 0.4.0

PlyResults adds a typed, bounded metadata classifier for caller-supplied Chess.com Events catalogue envelopes. This solves the distinction between an event collection, an individual room and an unknown input before a consumer attempts room/game projection.

- Preserve explicit source identity, scope, labels, raw source type, dates/status, advertised room IDs and independently supplied child-room references.
- Classify explicit team, individual, unknown and conflicting competition evidence independently from standings support.
- A child room is a reference, not automatically a playable round. Missing lists are not empty lists; no standings, complete membership, ranking or provider availability is inferred.
- Use Rust `plyresults::catalogue::classify_chesscom_catalogue_json(bytes, &CatalogueLimits::default())` with the `room-json` feature or Node/Web `classifyChessComCatalogue(bytes, limits?)`. Both share the native semantic core.

Existing XLSX, room and canonical contracts and provider support classifications remain unchanged. The new classifier is qualified on synthetic/structural cases against previously understood caller-envelope contracts, not a full raw actual-provider catalogue certification. No transport, credentials, endorsement or official standings promotion.

## Evidence and performance

The unchanged runtime passed 127 byte-identical existing native output/error comparisons versus 0.3.0, native Linux/macOS/Windows and MSRV qualification, Node and real Chromium/Firefox/WebKit parity, external Rust/npm TypeScript consumers and equal-work checks. A single-host synthetic 3.94 MB nested room with 25,000 ignored games and 5,000 players classified metadata in 5.71 ms median with 415 bytes of incremental peak allocation and identical output to the small room. This is an isolated structural measurement, not a live provider speed claim. Prior legacy timing variability is recorded; no unconditional speedup or zero-regression claim.

[Scope and limitations](qualification/plyresults-040-catalogue/RELEASE-SCOPE.md) · [Nonpublishing package rehearsal](https://github.com/forceply/plyresults/actions/runs/53145611747) · [Competitive qualification](https://github.com/forceply/plyresults/actions/runs/53145615730)
