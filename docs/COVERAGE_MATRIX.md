# PlyResults Coverage Matrix

PlyResults is a focused, pure tournament-results parser — **not** a general-purpose spreadsheet engine. Every supported shape, semantic guarantee, resource bound, and explicit non-goal is documented below.

## Supported Table Shapes

| Table kind | Provider export (`art`) | Native Rust entrypoint | JS/WASM entrypoint | Status |
| :--- | :--- | :--- | :--- | :--- |
| Team standings / ranking | `art=0` / `art=1` | `parse_xlsx_standings` / `parse_standings_sheet` | `parseXlsxStandings` | **Qualified** (native + WASM + local private oracle) |
| Individual standings / ranking | `art=1` | `parse_xlsx_standings` / `parse_standings_sheet` | `parseXlsxStandings` | **Qualified** (native + WASM + local private oracle) |
| Starting rank list (player & team) | `art=0` | `parse_xlsx_starting_list` / `parse_starting_list_sheet` | `parseXlsxStartingList` | **Qualified** (native + WASM synthetic suite) |
| Team round pairings (all rounds) | `art=2` (team) | `parse_xlsx_team_pairings` / `parse_pairings_sheet` | `parseXlsxTeamPairings` | **Qualified** (native + WASM + local private oracle) |
| Team board-by-board pairings | `art=3` | `parse_xlsx_board_pairings` / `parse_board_pairings_sheet` | `parseXlsxBoardPairings` | **Qualified** (native + WASM + local private oracle) |
| Team + board match merge | `art=2` + `art=3` | `merge_pairings_with_boards` | `mergePairingsWithBoards` | **Qualified** (validated round + stripped team-name join; reports unmatched/ambiguous without guessing) |
| Individual round pairings | `art=2` (individual) | `parse_xlsx_individual_pairings` / `parse_individual_pairings_sheet` | `parseXlsxIndividualPairings` | **Qualified** (native + WASM synthetic suite) |
| Published round schedule | `art=14` | `parse_xlsx_round_schedule` / `parse_round_schedule_sheet` | `parseXlsxRoundSchedule` | **Qualified** (native + WASM synthetic suite) |
| Published player history / card | `art=9` | `parse_xlsx_player_history` / `parse_player_history_sheet` | `parseXlsxPlayerHistory` | **Qualified** (native + WASM synthetic suite) |
| Derived round/team/player schedules | Derived from parsed pairings | `derive_round_schedule_from_pairings`, `derive_team_schedule`, `derive_player_schedule_from_team_pairings`, `derive_player_schedule_from_individual_pairings` | Matching camelCase exports | **Qualified** (uses published facts only; never fabricates rounds or games) |
| Auto table classification | Any supported shape above | `parse_xlsx_auto` / `parse_sheet_auto` | `parseXlsxAuto` | **Qualified** (rejects unrecognized/ambiguous shapes as `shape_changed`) |

## Semantic Guarantees

- **Multilingual & reordered headers:** Resolved by normalized meaning (`Rk.`/`Rg.`/`Rang`/`Место`/`מקום`, `Team`/`Mannschaft`/`Equipo`/`Équipe`/`Команда`, `Name`/`Spieler`/`Nombre`/`Игрок`, `Pts.`/`Punkte`/`Brettpunkte`/`Очки`, `MP`/`Mannschaftspunkte`, `Rtg`/`Elo`/`DWZ`, `SNo`/`No.`/`StartNr`, `TB1`..`TBN`, `Round`/`Runde`/`Ronda`/`Ronde`/`Тур`/`סיבוב`), never fixed column indexes.
- **Annotated tie-break resolution:** Reads `Tie BreakN:` / `WertungN:` footer annotations so match points and game points embedded in `TBn` columns are promoted to first-class fields while preserving their published meaning and remaining `TBn` columns.
- **Shared ranks:** Forward-fills blank rank cells in tied groups and marks every tied member with `rank_shared: true`.
- **Distinct missing vs zero vs unplayed vs bye vs forfeit:**
  - Absent/unavailable cells serialize as `None` / `null`, distinct from explicit `"0"`.
  - Pairings carry explicit `PairingStatus` (`played`, `unplayed`, `bye`, `unpaired`, `unknown`, `forfeit`, `awarded`) and preserve the source lexical result. Unpaired/unknown rows do not imply a game score; non-played awarded scores are never played wins.
- **Unknown columns:** Preserved in `columns` (`extra{index}`) with original header labels and aligned row values.
- **Workbook decoding:** Resolves `xl/workbook.xml` + `xl/_rels/workbook.xml.rels` first worksheet and optional `sharedStrings.xml`; supports shared strings, inline strings (`t="inlineStr"`), rich-text `<t>` runs (ignoring `<rPh>` phonetic runs), sparse/reordered cell references, cached formula values (`<v>` without evaluating `<f>`), and never decompresses embedded images/media/drawings/macros.

## Progressive Resource & Security Limits (`ParseLimits::default()`)

| Bound | Default | Enforced | Error code / detail |
| :--- | :--- | :--- | :--- |
| Compressed input size | `16 MiB` | Before ZIP parsing | `resource_limit` (`input_size_limit`) |
| ZIP central-directory entries | `1,024` | Before iterating entries | `resource_limit` (`zip_entry_count_limit`) |
| Single XML entry decompressed bytes | `16 MiB` | Declared header + streaming per chunk | `resource_limit` (`entry_uncompressed_limit`) |
| Aggregate decompressed bytes | `32 MiB` | Declared header + streaming per chunk | `resource_limit` (`total_uncompressed_limit`) |
| Compression ratio (above 64 KiB) | `100x` | Declared header + streaming per chunk | `resource_limit` (`zip_ratio_limit`) |
| Shared strings count | `200,000` | Before pushing `<si>` | `resource_limit` (`shared_strings_limit`) |
| XML nesting depth | `64` | On every start/empty tag | `resource_limit` (`xml_depth_limit`) |
| XML events per entry | `2,000,000` | Before every event read | `resource_limit` (`xml_event_limit`) |
| Worksheet rows | `25,000` | Before pushing `<row>` | `resource_limit` (`row_limit`) |
| Worksheet columns / sparse index | `256` | While parsing cell ref (`XFD1` rejected immediately) | `resource_limit` (`column_limit`) |
| Single cell UTF-8 bytes | `64 KiB` | Before appending text | `resource_limit` (`cell_size_limit`) |
| Aggregate cell UTF-8 bytes | `32 MiB` | Before appending text | `resource_limit` (`total_cell_bytes_limit`) |

## Explicitly unsupported / out of scope

- **Legacy binary `.xls` (OLE2), `.xlsb`, `.ods`, `.csv`, PDF, HTML scraping:** Rejected explicitly as `unsupported_format` (or `not_published` via `classify_export_response` for HTML "Record not found" responses).
- **Encrypted ZIPs, ZIP64, multi-disk ZIPs, compression methods other than Store (`0`) / Deflate (`8`):** Rejected as `unsupported_format`.
- **DTD / `<!DOCTYPE>` / external entities, UTF-16 XML, external worksheet relationships:** Rejected as `invalid_xml` or `unsupported_format`.
- **Multi-sheet workbooks beyond the first worksheet, chartsheets/dialogsheets, Excel formula evaluation, VBA macros, cell styles/formatting:** Not evaluated or unsupported.
- **Crosstable matrix views (`art=4` / `art=5` round-by-round crosstable columns) and FIDE TRF(x) export:** Not claimed in 0.2.0; unrecognized layouts return `shape_changed` rather than guessing.
- **HTTP transport, caching, rate limiting, authentication, UI, PGN/database drivers:** Intentionally outside the core library; consumers own network retrieval and caching.

## Canonical model (0.2.0)

`parse_tournament_xlsx` / `parseTournamentXlsx` expose all seven existing shape kinds via identical canonical primitives; `parse_tournament_team_pairings_with_boards` uses the same ambiguity-safe merge. Optional `retain_provider_details` preserves original parsed DTOs. `provider_support` / `providerSupport` reports Officially supported (Chess-results XLSX), Unofficially supported (caller-supplied Chess.com room projection within declared capabilities), and Experimental / not implemented (Lichess broadcasts, FIDE TRF, Swiss-Manager). Parser evidence and input contract are separate fields. Derived room views are always provisional; no live feed, endpoint scraping or authorization is provided. See ADR-005 and the exact candidate qualification receipt.

0.2.1 candidate adds experimental partial room observations with explicit
occurrence accounting and typed quarantine; strict existing projections and
verified spreadsheet support remain unchanged. No partial live provider claim.

## 0.3.0 release candidate: scoped caller-supplied room evidence

The public 0.2.1 release remains unchanged. The unpublished candidate exposes
`chesscom_room_capabilities()` / `chesscomRoomCapabilities()` to distinguish
verified actual-input observation parsing from synthetic-only formats and
unsupported official rankings or transport. The provider-wide Chess.com
support matrix remains experimental; scoped parser evidence is not a claim
about source availability, complete coverage or official ranking. See
[0.3.0 candidate scope](qualification/plyresults-030/RELEASE-SCOPE.md) and
[room provenance](CHESSCOM_ROOM_PROVENANCE.md).
