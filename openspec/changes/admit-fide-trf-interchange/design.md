## Context

FIDE defines tournament report files as a general exchange standard; supporting authorized local files expands tournament-system interoperability without web scraping.

## Goals / Non-Goals

Implement independent version-aware TRF06/TRF16/TRF26 read-only typed parsing with local byte input, explicit unknown/unsupported records, published facts and no pairing generation. Add exact native/WASM parity and fair MIT comparator qualification.

## Decisions

Use official FIDE 2026 handbook Annexure A plus older TRF06/16 definitions, record exact spec revisions and independent fixture rights. Version admission must be explicit or unambiguous with diagnostics, not guessed. Respect fixed-width byte/character columns as defined per version; CRLF/LF and BOM, Unicode name fields, record widths, rounds, results, not played/bye/forfeit, teams and both players' perspectives. Preserve unknown records/source spans safely, validate identity/rank/relations without synthesizing missing board numbers or schedule. Distinguish reported score/rank/tie-break from computed values. TRFx only documented independently admitted subset, no output writer or pairing engine initial scope. Compare pinned MIT @echecs/trf 4.1.1 full overlapping parse contract and py4swiss 0.6.0 subset; record unsupported fields, independent expected assertions are authority, not comparator majority.

## Risks / Trade-offs

Unknown provider schemas/record versions, source rights and incomplete published data are explicit gates; preserve correctness and truthful claims. Avoid broad runtime dependencies and unlike-workload speed comparisons.
