## Why

FIDE defines tournament report files as a general exchange standard; supporting authorized local files expands tournament-system interoperability without web scraping.

## What Changes

Implement independent version-aware TRF06/TRF16/TRF26 read-only typed parsing with local byte input, explicit unknown/unsupported records, published facts and no pairing generation. Add exact native/WASM parity and fair MIT comparator qualification.

## Capabilities

### New Capabilities

- `fide-trf-interchange`: FIDE defines tournament report files as a general exchange standard; supporting authorized local files expands tournament-system interoperability without web scraping.

### Modified Capabilities

None.

## Impact

PlyResults follow-up separate from 0.2 release. See `docs/research/TOURNAMENT-PROVIDER-LANDSCAPE-2026-12-28.md`. No package publication or consumer migration authorized.
