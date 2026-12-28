## ADDED Requirements

### Requirement: Lawful file admission

Research SHALL use only authorized local tournament files with documented provenance, privacy and rights, separate from any code license.

#### Scenario: Lawful file admission contract
- **WHEN** A provider advertises an automated download mechanism but no file-use permission is established
- **THEN** The file is not admitted and no alternate extraction is attempted.

### Requirement: Independent parity disposition

Research SHALL compare pinned offline decoder outputs with independently authoritative published facts, distinguish unsupported fields and report exact version scope.

#### Scenario: Independent parity disposition contract
- **WHEN** Comparator supplies a score but no rank or tie-break data
- **THEN** The evidence records supported score parity and missing rank/tie-break separately.

### Requirement: No production changes

This research SHALL not add a production binary decoder, package dependency or network fetch path before separate reviewed implementation approval.

#### Scenario: No production changes contract
- **WHEN** All candidate files and comparator checks pass
- **THEN** A scoped implementation proposal may be recommended; no package is published.
