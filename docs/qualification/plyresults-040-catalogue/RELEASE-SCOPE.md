# PlyResults 0.4.0 catalogue candidate — non-publishing scope

This is an additive candidate to the published 0.3.0 runtime. Version 0.4.0 is reserved in this checkout for review; Cargo publish=false and npm private=true. No tag, actual publication, dependent migration or support promotion is implied.

## API

Rust (room-json feature): `plyresults::catalogue::classify_chesscom_catalogue_json(bytes, &CatalogueLimits::default())`.
Generated Node/Web and TypeScript: `classifyChessComCatalogue(bytes, limits?)`.

The metadata-only result identifies Chess.com source namespace, explicit index, room or unknown and wrapper scope (detail, summary, unspecified). It preserves observed identity, labels, raw source type, optional date/status metadata, independently explicitly supplied child-room references and advertised room IDs. A room or child reference cannot be passed as a playable round merely because it resembles a route. Room competition classification separates team, individual, unknown and conflicting; it does not imply ranking support, match completion or official results. Existing canonical room, partial and official XLSX APIs and contract versions remain unchanged.

The classifier uses the existing serde_json borrowed raw-value feature for outer transport metadata; there is no new dependency or duplicate scan of the entire envelope. Source evidence: prior independently qualified caller-supplied room fixtures and known host envelope contracts establish the supported structural vocabulary. A private existing normalized cache exposed a parent collection and 13 dated room references erroneously treated as rounds. The raw provider index/capture files are not available for this review (missing or access restricted); no retrieval or restriction bypass was attempted, and no real names, IDs or raw payload bytes are copied into tests. New index/room classifier is a bounded synthetic/structural qualification, not a complete actual-provider certification. Lichess, TRF and Swiss-Manager parser support is unchanged; app transport, UI, routing, caching, authorization and privacy remain host-owned.

## Qualification gates

Use public synthetic cases and existing admitted fixtures only. Run strict OpenSpec, fmt, all-feature Clippy/tests, no-default tests, MSRV, docs, generated native/Node/Web parity, real hosted browser matrix, package rehearsal and unpacked external consumers. Compare old native public fixtures against exact 0.3.0 and run the separate synthetic classification benchmark, reporting p50/p95, allocated bytes/peak and retained output, not universal performance. Browser and cross-platform qualification plus independent review precede publication authorization. No package availability is claimed until actual registry verification.
