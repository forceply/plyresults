## Context

An Apache-2.0 Python decoder for native Swiss-Manager tournament files may offer richer local input, but format rights, version scope and parity must be verified before implementation.

## Goals / Non-Goals

Research-only admission gate for .tunx/.turx/.tumx/.tutx files; compare authorized local files against independent official published Excel/TRF data and pinned Python black-box. No production decoder, browser extraction or automatic downloads in this change.

## Decisions

Use owner/organizer-authorized local files only. Record exact variant/version, obtained rights, data privacy, format contract access and Apache-2.0 code/license/NOTICE provenance separately. Inspect permissive code only after admission, not proprietary/restricted implementation sources. Run pinned chess-results-api 0.1.1 executable on same files offline; compare full emitted typed rows to independently authoritative Excel/TRF fields and classify defaults, unknown values, absent rankings/tie-breaks and discrepancies. If insufficient rights or parity, hold explicitly. No website automation, unknown version guessed decoding, package dependency or production API. Decide future implementation separately.

## Risks / Trade-offs

Unknown provider schemas/record versions, source rights and incomplete published data are explicit gates; preserve correctness and truthful claims. Avoid broad runtime dependencies and unlike-workload speed comparisons.
