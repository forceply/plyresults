## ADDED Requirements

### Requirement: Typed bounded Chess.com catalogue envelope observation

The library SHALL classify caller-supplied single Events envelopes only from explicit structural evidence as index, room or unknown, preserve source identity and dates as observed, and distinguish a hydrated detail from a summary. It SHALL NOT retrieve providers, guess event kind from a label, infer completeness, fabricate rounds, or treat a child room reference as a playable round.

#### Scenario: Dated collection children

- **WHEN** a valid index detail supplies several distinct child rooms
- **THEN** the result identifies an index detail with exactly the supplied child identities, labels and dates in order, including missing optional data without inheritance

#### Scenario: Unresolved summary

- **WHEN** a search summary supplies an explicit index type or multiple admitted room identifiers without child details
- **THEN** it identifies an index summary without fabricating resolved child rooms

#### Scenario: Ambiguous or conflicting evidence

- **WHEN** the shape lacks reliable kind evidence
- **THEN** the result is unknown
- **AND WHEN** recognized evidence conflicts, supplied child identifiers repeat, malformed known fields are present, or resource bounds fail
- **THEN** a deterministic structured error is returned rather than ambiguous or partial fabricated output

#### Scenario: Room and language parity

- **WHEN** a room-specific envelope is classified or any supported input is tested in native and WASM
- **THEN** identical semantic output or stable error is returned without classifying actual rounds as children
- **AND** existing room and spreadsheet APIs preserve their behavior

### Requirement: Competition structure independent of rank support

The catalogue SHALL distinguish explicit consistent team, explicit consistent individual, unknown, and conflicting competition metadata within room/child-room references. It SHALL preserve raw eventType, format and expectedBoards where supplied without treating board count, name, missing games or unknown token as a team/individual claim. Ranking support remains the distinct existing room projection contract.

#### Scenario: Pre-start team or individual room

- **WHEN** a coherent explicit team or individual type is supplied before any games or rounds
- **THEN** the room retains that explicit structure without producing standings, games or fictitious schedules

#### Scenario: Unsupported and conflicting formats

- **WHEN** a known team type has an unknown ranking format
- **THEN** the structural result can remain team without promising ranking support
- **AND WHEN** explicit individual/team evidence conflicts or both format tokens are unknown
- **THEN** the competition class is respectively conflicting or unknown, never default individual
