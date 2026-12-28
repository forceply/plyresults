# Qualify real tournament providers and competitive performance (0.2.0)

## Why

The published 0.1.0 qualification proved synthetic correctness and a
private official HTML/XLSX oracle, but its public comparator script only
reported availability. The release evidence contains 25 private official
cases (2,088 fact assertions) and seven MIT Python comparisons (308 rows),
without repeatable committed execution or a run of R chessResults. The
generic workbook comparisons need exact equal-cell output and raw repeatable
measurements. Build a durable qualification lab before optimizing 0.2.0.

## What Changes

- Independent fixed registry 0.1.0 baseline Rust and WASM consumers, with
  exact synthetic cell/semantic parity against pinned Calamine and ExcelJS
  and warm/cold, allocation and resource evidence.
- Fixed manifests of lawful official HTML/XLSX source hashes and independently
  normalized expected output; private captures remain out of GitHub.
- Actual MIT Python HTML parsing and separate GPL R public API invocation
  on the same selected tournament, comparing only equivalent semantics
  and distinguishing retrieval from parser time. No GPL source inspection,
  linking or implementation reuse.
- Establish a repeatable, bounded performance optimization process focusing
  on owned decoder and classification allocation hot paths while preserving
  all progressive resource and exact output guarantees.

## Capabilities

### Added Capabilities

- `competitive-qualification`: source admission, deterministic parity,
  independent competitor execution, allocation/resource and performance
  gates, reproducible public CI and local private evidence.

## Impact

Test-only qualification scripts, manifests, workflow and docs; no new
runtime dependency or publication in this change. Follow ForcePly
ADR-006, project ADRs 001–003, and the separate 0.2.0 provider expansion
change. Coordinate eventual merge; do not modify release tag or publish
without owner acceptance.
