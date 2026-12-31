use plyresults::{
    BoardColor, ChessResultsRef, ErrorCode, EventKind, PairingStatus, ParseLimits, ParsedSheet,
    SCHEMA_VERSION, build_chess_results_export_url, classify_export_response, clean_team_name,
    derive_player_schedule_from_individual_pairings, derive_player_schedule_from_team_pairings,
    derive_round_schedule_from_pairings, derive_team_schedule, is_allowed_chess_results_host,
    merge_pairings_with_boards, parse_board_pairings_sheet, parse_chess_results_url,
    parse_individual_pairings_sheet, parse_pairings_sheet, parse_player_history_sheet,
    parse_round_schedule_sheet, parse_standings_sheet, parse_starting_list_sheet, parse_xlsx_auto,
    parse_xlsx_board_pairings, parse_xlsx_individual_pairings, parse_xlsx_player_history,
    parse_xlsx_round_schedule, parse_xlsx_standings, parse_xlsx_starting_list,
    parse_xlsx_team_pairings, read_xlsx_sheet, read_xlsx_sheet_with_limits,
};

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if (crc & 1) != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

struct RawZipEntry<'a> {
    name: &'a str,
    data: Vec<u8>,
    method: u16,
    flags: u16,
    crc_override: Option<u32>,
    uncomp_override: Option<u32>,
    lfh_uncomp_override: Option<u32>,
}

impl<'a> RawZipEntry<'a> {
    fn stored(name: &'a str, data: &[u8]) -> Self {
        Self {
            name,
            data: data.to_vec(),
            method: 0,
            flags: 0,
            crc_override: None,
            uncomp_override: None,
            lfh_uncomp_override: None,
        }
    }

    fn deflated(name: &'a str, plain: &[u8]) -> Self {
        let compressed = miniz_oxide::deflate::compress_to_vec(plain, 6);
        Self {
            name,
            data: compressed,
            method: 8,
            flags: 0,
            crc_override: Some(crc32(plain)),
            uncomp_override: Some(plain.len() as u32),
            lfh_uncomp_override: None,
        }
    }
}

fn build_zip(entries: &[RawZipEntry<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for e in entries {
        let lfh_offset = out.len() as u32;
        let name_bytes = e.name.as_bytes();
        let comp_len = e.data.len() as u32;
        let uncomp_len = e.uncomp_override.unwrap_or(comp_len);
        let lfh_uncomp = e.lfh_uncomp_override.unwrap_or(uncomp_len);
        let crc = e.crc_override.unwrap_or_else(|| crc32(&e.data));

        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&e.flags.to_le_bytes());
        out.extend_from_slice(&e.method.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_len.to_le_bytes());
        out.extend_from_slice(&lfh_uncomp.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&e.data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&e.flags.to_le_bytes());
        central.extend_from_slice(&e.method.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&comp_len.to_le_bytes());
        central.extend_from_slice(&uncomp_len.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&lfh_offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);

    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn col_letters(mut idx: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push((b'A' + (idx % 26) as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    s.into_iter().rev().collect()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const NS_MAIN: &str = concat!(
    "http",
    "://schemas.openxmlformats.org/spreadsheetml/2006/main"
);
const NS_REL: &str = concat!(
    "http",
    "://schemas.openxmlformats.org/officeDocument/2006/relationships"
);
const NS_PKG: &str = concat!(
    "http",
    "://schemas.openxmlformats.org/package/2006/relationships"
);

fn build_xlsx_from_rows(rows: &[Vec<&str>]) -> Vec<u8> {
    let workbook = format!(
        r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let rels = format!(
        r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#
    );

    let mut shared: Vec<String> = Vec::new();
    let mut sheet = format!(
        r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?><worksheet xmlns="{NS_MAIN}"><sheetData>"#
    );
    for (r_idx, row) in rows.iter().enumerate() {
        let r_num = r_idx + 1;
        sheet.push_str(&format!(r#"<row r="{r_num}">"#));
        for (c_idx, val) in row.iter().enumerate() {
            if val.is_empty() {
                continue;
            }
            let cell_ref = format!("{}{}", col_letters(c_idx), r_num);
            if val.parse::<f64>().is_ok() && !val.starts_with('+') {
                sheet.push_str(&format!(r#"<c r="{cell_ref}"><v>{val}</v></c>"#));
            } else {
                let ss_idx = shared.len();
                shared.push((*val).to_string());
                sheet.push_str(&format!(r#"<c r="{cell_ref}" t="s"><v>{ss_idx}</v></c>"#));
            }
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");

    let mut ss_xml = format!(
        r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?><sst xmlns="{NS_MAIN}">"#
    );
    for s in &shared {
        ss_xml.push_str(&format!("<si><t>{}</t></si>", xml_escape(s)));
    }
    ss_xml.push_str("</sst>");

    build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", workbook.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/sharedStrings.xml", ss_xml.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ])
}

#[test]
fn team_standings_annotated_tiebreaks_shared_ranks_and_unknown_cols() {
    let xlsx = build_xlsx_from_rows(&[
        vec!["From the Tournament-Database of Chess-Results"],
        vec!["Synthetic Team Cup 2026"],
        vec!["Organizer(s) : Synthetic Federation"],
        vec!["Date : 2026/05/01 to 2026/05/05"],
        vec!["Final Ranking after 5 Rounds"],
        vec![
            "Rk.",
            "SNo",
            "FED",
            "",
            "Team",
            "Games",
            "+",
            "=",
            "-",
            "TB1",
            "TB2",
            "TB3",
            "CustomTag",
        ],
        vec![
            "1", "2", "POL", "", "Alpha", "5", "4", "1", "0", "9", "42.5", "15", "Gold",
        ],
        vec![
            "", "5", "ISR", "", "Beta", "5", "4", "1", "0", "9", "42.5", "15", "Silver",
        ],
        vec![
            "3", "1", "", "", "Gamma", "5", "0", "0", "5", "0", "10.0", "0", "",
        ],
        vec!["Annotation"],
        vec!["Tie Break1: Matchpoints (2 for wins, 1 for Draws, 0 for Losses)"],
        vec!["Tie Break2: Sonneborn-Berger"],
        vec!["Tie Break3: points (game-points)"],
    ]);

    let table = parse_xlsx_standings(&xlsx).unwrap();
    assert_eq!(table.schema_version, SCHEMA_VERSION);
    assert_eq!(table.kind, EventKind::Team);
    assert_eq!(table.title.as_deref(), Some("Final Ranking after 5 Rounds"));
    assert_eq!(
        table.metadata.tournament_name.as_deref(),
        Some("Synthetic Team Cup 2026")
    );
    assert_eq!(
        table.match_points_meaning.as_deref(),
        Some("Matchpoints (2 for wins, 1 for Draws, 0 for Losses)")
    );
    assert_eq!(
        table.game_points_meaning.as_deref(),
        Some("points (game-points)")
    );

    let col_keys: Vec<&str> = table.columns.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(
        col_keys,
        vec!["games", "plus", "equal", "minus", "tb2", "extra12"]
    );
    assert_eq!(table.columns[5].label, "CustomTag");
    assert_eq!(
        table.columns[4].meaning.as_deref(),
        Some("Sonneborn-Berger")
    );

    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[0].rank.as_deref(), Some("1"));
    assert!(table.rows[0].rank_shared);
    assert_eq!(table.rows[1].rank.as_deref(), Some("1"));
    assert!(table.rows[1].rank_shared);
    assert_eq!(table.rows[2].rank.as_deref(), Some("3"));
    assert!(!table.rows[2].rank_shared);

    assert_eq!(table.rows[2].federation, None);
    assert_eq!(table.rows[2].match_points.as_deref(), Some("0"));
    assert_eq!(table.rows[2].game_points.as_deref(), Some("0"));
    assert_eq!(table.rows[2].values[5], None);
    assert_eq!(table.rows[0].values[5].as_deref(), Some("Gold"));
}

#[test]
fn multilingual_german_individual_standings_and_reordered_headers() {
    let xlsx = build_xlsx_from_rows(&[
        vec!["Endstand nach 7 Runden"],
        vec![
            "Punkte", "Spieler", "Titel", "Land", "DWZ", "Rg.", "StartNr", "TB1",
        ],
        vec![
            "6,5",
            "Mueller, Hans",
            "IM",
            "GER",
            "2410",
            "1",
            "3",
            "31.5",
        ],
        vec!["0", "Unrated, Zero", "", "AUT", "0", "2", "12", "0"],
        vec!["Wertung1: Buchholz"],
    ]);

    let table = parse_xlsx_standings(&xlsx).unwrap();
    assert_eq!(table.kind, EventKind::Player);
    assert_eq!(table.rows[0].rank.as_deref(), Some("1"));
    assert_eq!(table.rows[0].name, "Mueller, Hans");
    assert_eq!(table.rows[0].title.as_deref(), Some("IM"));
    assert_eq!(table.rows[0].federation.as_deref(), Some("GER"));
    assert_eq!(table.rows[0].rating.as_deref(), Some("2410"));
    assert_eq!(table.rows[0].game_points.as_deref(), Some("6,5"));
    assert_eq!(table.rows[0].match_points, None);
    assert_eq!(table.rows[1].title, None);
    assert_eq!(table.rows[1].rating.as_deref(), Some("0"));
    assert_eq!(table.rows[1].game_points.as_deref(), Some("0"));
    assert_eq!(table.columns[1].meaning.as_deref(), Some("Buchholz"));
}

#[test]
fn starting_list_parsing_and_auto_detection() {
    let xlsx = build_xlsx_from_rows(&[
        vec!["Starting rank"],
        vec!["No.", "", "Name", "FideID", "FED", "Rtg", "Club/City"],
        vec![
            "1",
            "GM",
            "Alpha, One",
            "1234567",
            "ENG",
            "2700",
            "London CC",
        ],
        vec!["2", "", "Beta, Two", "", "FRA", "0", ""],
    ]);

    let list = parse_xlsx_starting_list(&xlsx).unwrap();
    assert_eq!(list.kind, EventKind::Player);
    assert_eq!(list.rows.len(), 2);
    assert_eq!(list.rows[0].start_no.as_deref(), Some("1"));
    assert_eq!(list.rows[0].title.as_deref(), Some("GM"));
    assert_eq!(list.rows[0].fide_id.as_deref(), Some("1234567"));
    assert_eq!(list.rows[0].club_or_city.as_deref(), Some("London CC"));
    assert_eq!(list.rows[1].title, None);
    assert_eq!(list.rows[1].fide_id, None);
    assert_eq!(list.rows[1].rating.as_deref(), Some("0"));

    assert!(matches!(
        parse_xlsx_auto(&xlsx).unwrap(),
        ParsedSheet::StartingList(_)
    ));
}

#[test]
fn team_pairings_board_pairings_merge_ambiguity_and_schedules() {
    let team_xlsx = build_xlsx_from_rows(&[
        vec!["Team-Pairings of all rounds"],
        vec!["Round 1 on 2026/09/11 at 15:00"],
        vec![
            "No.", "SNo", "FED", "Team", "Pts.", "MP", "Res.", ":", "Res.", "MP", "Pts.", "Team",
            "FED", "SNo",
        ],
        vec![
            "1",
            "1",
            "POL",
            "Poland *)",
            "4",
            "2",
            "2½",
            ":",
            "1½",
            "0",
            "1½",
            "Mongolia",
            "MGL",
            "2",
        ],
        vec![
            "2", "3", "ISR", "Israel", "0", "0", "", ":", "", "0", "0", "France", "FRA", "4",
        ],
        vec![
            "3",
            "5",
            "UZB",
            "Uzbekistan 2",
            "2",
            "2",
            "2",
            ":",
            "0",
            "0",
            "0",
            "bye",
            "",
            "-1",
        ],
    ]);

    let board_xlsx = build_xlsx_from_rows(&[
        vec!["Board Pairings"],
        vec!["Round 1 on 2026/09/11 at 15:00"],
        vec![
            "Bo.",
            "1",
            "Poland (POL)",
            "Rtg",
            "-",
            "2",
            "Mongolia (MGL)",
            "Rtg",
            "2½ : 1½",
        ],
        vec![
            "1/1",
            "IM",
            "Player A (w)",
            "2400",
            "-",
            "FM",
            "Player B (b)",
            "2300",
            "1 - 0",
        ],
        vec![
            "1/2",
            "",
            "Player C (b)",
            "2200",
            "-",
            "",
            "Player D (w)",
            "2100",
            "",
        ],
    ]);

    let mut team_table = parse_xlsx_team_pairings(&team_xlsx).unwrap();
    let boards_table = parse_xlsx_board_pairings(&board_xlsx).unwrap();

    assert_eq!(team_table.rounds.len(), 1);
    assert_eq!(team_table.rounds[0].date.as_deref(), Some("2026/09/11"));
    assert_eq!(team_table.rounds[0].time.as_deref(), Some("15:00"));
    assert_eq!(team_table.rounds[0].rows[0].white_team, "Poland");
    assert_eq!(team_table.rounds[0].rows[0].white_team_raw, "Poland *)");
    assert_eq!(team_table.rounds[0].rows[0].status, PairingStatus::Played);
    assert_eq!(team_table.rounds[0].rows[1].status, PairingStatus::Unplayed);
    assert_eq!(team_table.rounds[0].rows[1].result, None);
    assert_eq!(team_table.rounds[0].rows[2].status, PairingStatus::Bye);

    let report = merge_pairings_with_boards(&mut team_table, &boards_table);
    assert_eq!(report.matched_matches, 1);
    assert_eq!(report.unmatched_team_matches.len(), 1);
    assert_eq!(report.unmatched_team_matches[0].white_team, "Israel");
    assert!(report.ambiguous_matches.is_empty());

    let boards = &team_table.rounds[0].rows[0].boards;
    assert_eq!(boards.len(), 2);
    assert_eq!(boards[0].white_name.as_deref(), Some("Player A"));
    assert_eq!(boards[0].black_name.as_deref(), Some("Player B"));
    assert_eq!(boards[0].status, PairingStatus::Played);
    assert_eq!(boards[1].white_name.as_deref(), Some("Player D"));
    assert_eq!(boards[1].black_name.as_deref(), Some("Player C"));
    assert_eq!(boards[1].status, PairingStatus::Unplayed);
    assert_eq!(boards[1].result, None);

    let team_sched = derive_team_schedule(&team_table, "Poland");
    assert_eq!(team_sched.entries.len(), 1);
    assert_eq!(team_sched.entries[0].opponent.as_deref(), Some("Mongolia"));
    let player_sched = derive_player_schedule_from_team_pairings(&team_table, "Player C");
    assert_eq!(player_sched.entries.len(), 1);
    assert_eq!(player_sched.entries[0].color, BoardColor::Black);
    assert_eq!(player_sched.entries[0].team.as_deref(), Some("Poland"));
    assert_eq!(
        player_sched.entries[0].opponent_team.as_deref(),
        Some("Mongolia")
    );

    let derived_rounds = derive_round_schedule_from_pairings(&team_table);
    assert_eq!(derived_rounds.entries.len(), 1);
    assert_eq!(
        derived_rounds.entries[0].date.as_deref(),
        Some("2026/09/11")
    );

    let mut dup_boards = boards_table.clone();
    dup_boards.rounds[0]
        .rows
        .push(boards_table.rounds[0].rows[0].clone());
    let mut team_table2 = parse_xlsx_team_pairings(&team_xlsx).unwrap();
    let ambig_report = merge_pairings_with_boards(&mut team_table2, &dup_boards);
    assert_eq!(ambig_report.matched_matches, 0);
    assert_eq!(ambig_report.ambiguous_matches.len(), 1);
    assert_eq!(ambig_report.ambiguous_matches[0].candidate_count, 2);
    assert!(team_table2.rounds[0].rows[0].boards.is_empty());
    assert!(!team_table2.warnings.is_empty());
}

#[test]
fn individual_pairings_round_schedule_and_player_history() {
    let indiv_xlsx = build_xlsx_from_rows(&[
        vec!["Pairings"],
        vec!["Round 1 on 2026/08/10 at 10:00"],
        vec![
            "Bo.", "No.", "", "Name", "Rtg", "Pts.", "Result", "Pts.", "", "Name", "Rtg", "No.",
        ],
        vec![
            "1", "1", "GM", "Alice", "2650", "0", "1 - 0", "0", "IM", "Bob", "2450", "2",
        ],
        vec![
            "2", "3", "", "Carol", "2200", "0", "+ - -", "0", "", "Dave", "2100", "4",
        ],
        vec!["3", "5", "", "Eve", "2000", "0", "1", "", "", "bye", "", ""],
    ]);
    let indiv = parse_xlsx_individual_pairings(&indiv_xlsx).unwrap();
    assert_eq!(indiv.rounds.len(), 1);
    assert_eq!(indiv.rounds[0].rows.len(), 3);
    assert_eq!(indiv.rounds[0].rows[0].status, PairingStatus::Played);
    assert_eq!(indiv.rounds[0].rows[1].status, PairingStatus::Forfeit);
    assert_eq!(indiv.rounds[0].rows[2].status, PairingStatus::Bye);
    assert_eq!(indiv.rounds[0].rows[2].black_name, None);

    let sched = derive_player_schedule_from_individual_pairings(&indiv, "Bob");
    assert_eq!(sched.entries.len(), 1);
    assert_eq!(sched.entries[0].color, BoardColor::Black);
    assert_eq!(sched.entries[0].opponent.as_deref(), Some("Alice"));

    let sched_xlsx = build_xlsx_from_rows(&[
        vec!["Tournament schedule"],
        vec!["Rd.", "Date", "Time"],
        vec!["1", "2026/08/10", "10:00"],
        vec!["2", "2026/08/10", "16:00"],
    ]);
    let rs = parse_xlsx_round_schedule(&sched_xlsx).unwrap();
    assert_eq!(rs.entries.len(), 2);
    assert_eq!(rs.entries[1].time.as_deref(), Some("16:00"));

    let hist_xlsx = build_xlsx_from_rows(&[
        vec!["Player info"],
        vec!["Name : Alice"],
        vec![
            "Rd.", "Bo.", "SNo", "", "Name", "Rtg", "FED", "Color", "Res.",
        ],
        vec!["1", "1", "2", "IM", "Bob", "2450", "ENG", "w", "1"],
        vec!["2", "1", "3", "", "Carol", "2200", "FRA", "b", ""],
    ]);
    let hist = parse_xlsx_player_history(&hist_xlsx).unwrap();
    assert_eq!(hist.player_name.as_deref(), Some("Alice"));
    assert_eq!(hist.rows.len(), 2);
    assert_eq!(hist.rows[0].color, BoardColor::White);
    assert_eq!(hist.rows[0].status, PairingStatus::Played);
    assert_eq!(hist.rows[1].color, BoardColor::Black);
    assert_eq!(hist.rows[1].status, PairingStatus::Unplayed);
    assert_eq!(hist.rows[1].result, None);
}

#[test]
fn inline_strings_rich_text_sparse_reordered_cells_and_formulas() {
    let wb = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let rels = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#
    );
    let ss = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><sst xmlns="{NS_MAIN}"><si><r><t>Pol&#269;ka </t></r><r><t>&amp; Co</t></r><rPh sb="0" eb="1"><t>PHONETIC</t></rPh></si></sst>"#
    );
    let sheet = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="1"><c r="D1" t="inlineStr"><is><t>Inline &#xe9;</t></is></c><c r="A1" t="s"><v>0</v></c><c r="B1"><f>SUM(A1:A2)</f><v>42</v></c></row></sheetData></worksheet>"#
    );
    let xlsx = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/sharedStrings.xml", ss.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", sheet.as_bytes()),
        RawZipEntry {
            name: "xl/media/flag1.png",
            data: vec![0xFF, 0x00, 0xAA],
            method: 8,
            flags: 0,
            crc_override: Some(0),
            uncomp_override: Some(100),
            lfh_uncomp_override: None,
        },
    ]);

    let rows = read_xlsx_sheet(&xlsx).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0], vec!["Polčka & Co", "42", "", "Inline é"]);
}

#[test]
fn adversarial_formats_and_corrupt_archives() {
    assert_eq!(
        read_xlsx_sheet(b"").unwrap_err().code,
        ErrorCode::InvalidArchive
    );
    assert_eq!(
        read_xlsx_sheet(b"not a zip file").unwrap_err().code,
        ErrorCode::InvalidArchive
    );
    assert_eq!(
        read_xlsx_sheet(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1legacy xls")
            .unwrap_err()
            .code,
        ErrorCode::UnsupportedFormat
    );
    assert_eq!(
        read_xlsx_sheet(b"%PDF-1.7\n").unwrap_err().code,
        ErrorCode::UnsupportedFormat
    );
    assert_eq!(
        read_xlsx_sheet(b"<!DOCTYPE html><html><body>Record not found</body></html>")
            .unwrap_err()
            .code,
        ErrorCode::UnsupportedFormat
    );

    let valid = build_xlsx_from_rows(&[vec!["A"]]);
    let truncated = &valid[..valid.len() / 2];
    assert_eq!(
        read_xlsx_sheet(truncated).unwrap_err().code,
        ErrorCode::InvalidArchive
    );

    let traversal = build_zip(&[RawZipEntry::stored("../evil.xml", b"<a/>")]);
    assert_eq!(
        read_xlsx_sheet(&traversal).unwrap_err().code,
        ErrorCode::InvalidArchive
    );

    let dup = build_zip(&[
        RawZipEntry::stored("xl/worksheets/sheet1.xml", b"<worksheet/>"),
        RawZipEntry::stored("XL/WORKSHEETS/SHEET1.XML", b"<worksheet/>"),
    ]);
    assert_eq!(
        read_xlsx_sheet(&dup).unwrap_err().code,
        ErrorCode::InvalidArchive
    );

    let mut enc = RawZipEntry::stored("xl/worksheets/sheet1.xml", b"<worksheet/>");
    enc.flags = 0x0001;
    let encrypted = build_zip(&[enc]);
    assert_eq!(
        read_xlsx_sheet(&encrypted).unwrap_err().code,
        ErrorCode::UnsupportedFormat
    );

    let mut m9 = RawZipEntry::stored("xl/worksheets/sheet1.xml", b"<worksheet/>");
    m9.method = 9;
    let unsupported_method = build_zip(&[m9]);
    assert_eq!(
        read_xlsx_sheet(&unsupported_method).unwrap_err().code,
        ErrorCode::UnsupportedFormat
    );

    let mut bad_crc = RawZipEntry::stored("xl/worksheets/sheet1.xml", b"<worksheet/>");
    bad_crc.crc_override = Some(0xDEAD_BEEF);
    let crc_zip = build_zip(&[bad_crc]);
    assert_eq!(
        read_xlsx_sheet(&crc_zip).unwrap_err().code,
        ErrorCode::InvalidArchive
    );

    let mut dishonest = RawZipEntry::stored("xl/worksheets/sheet1.xml", b"<worksheet/>");
    dishonest.lfh_uncomp_override = Some(999);
    let dishonest_zip = build_zip(&[dishonest]);
    assert_eq!(
        read_xlsx_sheet(&dishonest_zip).unwrap_err().code,
        ErrorCode::InvalidArchive
    );
}

#[test]
fn adversarial_zip_bomb_and_progressive_limits() {
    let zeros = vec![b' '; 2 * 1024 * 1024];
    let bomb = build_zip(&[RawZipEntry::deflated("xl/worksheets/sheet1.xml", &zeros)]);
    let err = read_xlsx_sheet(&bomb).unwrap_err();
    assert_eq!(err.code, ErrorCode::ResourceLimit);
    assert_eq!(err.detail.as_deref(), Some("zip_ratio_limit"));

    let mut sneaky = RawZipEntry::deflated("xl/worksheets/sheet1.xml", &zeros);
    sneaky.uncomp_override = Some(1024);
    let sneaky_bomb = build_zip(&[sneaky]);
    let limits = ParseLimits {
        max_entry_uncompressed_bytes: 128 * 1024,
        max_total_uncompressed_bytes: 256 * 1024,
        ..ParseLimits::default()
    };
    let err2 = read_xlsx_sheet_with_limits(&sneaky_bomb, &limits).unwrap_err();
    assert_eq!(err2.code, ErrorCode::ResourceLimit);

    let sparse_xml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="1"><c r="XFD1"><v>1</v></c></row></sheetData></worksheet>"#
    );
    let sparse_zip = build_zip(&[RawZipEntry::deflated(
        "xl/worksheets/sheet1.xml",
        sparse_xml.as_bytes(),
    )]);
    let err3 = read_xlsx_sheet(&sparse_zip).unwrap_err();
    assert_eq!(err3.code, ErrorCode::ResourceLimit);
    assert_eq!(err3.detail.as_deref(), Some("column_limit"));

    let mut rows_xml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData>"#
    );
    for i in 1..=12 {
        rows_xml.push_str(&format!(r#"<row r="{i}"><c r="A{i}"><v>{i}</v></c></row>"#));
    }
    rows_xml.push_str("</sheetData></worksheet>");
    let row_zip = build_zip(&[RawZipEntry::deflated(
        "xl/worksheets/sheet1.xml",
        rows_xml.as_bytes(),
    )]);
    let row_limits = ParseLimits {
        max_rows: 10,
        ..ParseLimits::default()
    };
    let err4 = read_xlsx_sheet_with_limits(&row_zip, &row_limits).unwrap_err();
    assert_eq!(err4.code, ErrorCode::ResourceLimit);
    assert_eq!(err4.detail.as_deref(), Some("row_limit"));
}

#[test]
fn adversarial_xml_doctype_entities_utf16_and_ambiguous_shapes() {
    let xxe = br#"<?xml version="1.0" encoding="utf-8"?><!DOCTYPE foo [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><worksheet><sheetData/></worksheet>"#;
    let xxe_zip = build_zip(&[RawZipEntry::deflated("xl/worksheets/sheet1.xml", xxe)]);
    let err = read_xlsx_sheet(&xxe_zip).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidXml);
    assert_eq!(err.detail.as_deref(), Some("forbidden_doctype"));

    let utf16 = b"\xFF\xFE<\x00w\x00/\x00>\x00";
    let utf16_zip = build_zip(&[RawZipEntry::stored("xl/worksheets/sheet1.xml", utf16)]);
    assert_eq!(
        read_xlsx_sheet(&utf16_zip).unwrap_err().code,
        ErrorCode::UnsupportedFormat
    );

    let oob_sheet = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="1"><c r="A1" t="s"><v>99</v></c></row></sheetData></worksheet>"#
    );
    let oob_zip = build_zip(&[RawZipEntry::deflated(
        "xl/worksheets/sheet1.xml",
        oob_sheet.as_bytes(),
    )]);
    assert_eq!(
        read_xlsx_sheet(&oob_zip).unwrap_err().code,
        ErrorCode::InvalidXml
    );

    let unrelated = vec![
        vec!["From the Tournament-Database of Chess-Results".to_string()],
        vec!["Chairman".to_string(), "Organizer".to_string()],
    ];
    assert_eq!(
        parse_standings_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_starting_list_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_pairings_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_board_pairings_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_individual_pairings_sheet(&unrelated)
            .unwrap_err()
            .code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_round_schedule_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
    assert_eq!(
        parse_player_history_sheet(&unrelated).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
}

#[test]
fn provider_url_validation_and_export_classification() {
    let scheme = "https";
    let base_domain = concat!("chess-results", ".com");
    assert!(is_allowed_chess_results_host(base_domain));
    assert!(is_allowed_chess_results_host(&format!("s1.{base_domain}")));
    assert!(is_allowed_chess_results_host(&format!("s12.{base_domain}")));
    assert!(!is_allowed_chess_results_host(&format!(
        "evil-{base_domain}"
    )));
    assert!(!is_allowed_chess_results_host("127.0.0.1"));

    let sample_url = format!("{scheme}://s1.{base_domain}/tnr1470206.aspx?lan=1&art=3&rd=2");
    let r = parse_chess_results_url(&sample_url).unwrap();
    assert_eq!(
        r,
        ChessResultsRef {
            tnr: "1470206".to_string(),
            art: 3,
            round: Some(2),
            language: 1,
        }
    );
    assert_eq!(
        build_chess_results_export_url(&r).unwrap(),
        format!(
            "{scheme}://{base_domain}/tnr1470206.aspx?lan=1&zeilen=0&turdet=NO&flag=NO&art=3&rd=2&prt=4&excel=2010"
        )
    );

    assert_eq!(
        parse_chess_results_url(&format!("{scheme}://user:pass@{base_domain}/tnr123.aspx"))
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );
    let other_host = concat!("example", ".org");
    assert_eq!(
        parse_chess_results_url(&format!("{scheme}://{other_host}/tnr123.aspx"))
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );

    assert_eq!(
        classify_export_response("text/html; charset=utf-8", b"<html>Record not found</html>")
            .unwrap_err()
            .code,
        ErrorCode::NotPublished
    );
    assert_eq!(
        classify_export_response("application/octet-stream", b"<!DOCTYPE html><html></html>")
            .unwrap_err()
            .code,
        ErrorCode::NotPublished
    );
    assert_eq!(
        classify_export_response("", b"").unwrap_err().code,
        ErrorCode::NotPublished
    );
    assert!(
        classify_export_response(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            b"PK\x03\x04..."
        )
        .is_ok()
    );

    assert_eq!(clean_team_name("Jamaica (JAM)"), "Jamaica");
    assert_eq!(clean_team_name("Uzbekistan 2 (UZB)"), "Uzbekistan 2");
    assert_eq!(clean_team_name("Uzbekistan *)"), "Uzbekistan");
    assert_eq!(clean_team_name("Korea (South)"), "Korea (South)");
}

#[test]
fn regression_truncated_worksheet_row_is_rejected_not_partial() {
    let wb = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let rels = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
    );
    let truncated_sheet = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>Alice</t></is></c></row><row r="2"><c r="A2" t="inlineStr"><is><t>Bob</t></is></c>"#
    );
    let zip = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", truncated_sheet.as_bytes()),
    ]);
    let err = read_xlsx_sheet(&zip).unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidXml);
    assert_eq!(err.detail.as_deref(), Some("truncated_xml"));
}

#[test]
fn regression_duplicate_cell_row_and_inconsistent_coords_rejected() {
    let wb = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let rels = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
    );

    let dup_cell = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="2"><c r="B2"><v>1</v></c><c r="B2"><v>2</v></c></row></sheetData></worksheet>"#
    );
    let z1 = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", dup_cell.as_bytes()),
    ]);
    let e1 = read_xlsx_sheet(&z1).unwrap_err();
    assert_eq!(e1.code, ErrorCode::InvalidXml);
    assert_eq!(e1.detail.as_deref(), Some("duplicate_cell"));

    let dup_row = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="1"><c r="A1"><v>1</v></c></row><row r="1"><c r="A1"><v>2</v></c></row></sheetData></worksheet>"#
    );
    let z2 = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", dup_row.as_bytes()),
    ]);
    let e2 = read_xlsx_sheet(&z2).unwrap_err();
    assert_eq!(e2.code, ErrorCode::InvalidXml);
    assert_eq!(e2.detail.as_deref(), Some("duplicate_row"));

    let mismatch = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData><row r="2"><c r="A99"><v>1</v></c></row></sheetData></worksheet>"#
    );
    let z3 = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", mismatch.as_bytes()),
    ]);
    let e3 = read_xlsx_sheet(&z3).unwrap_err();
    assert_eq!(e3.code, ErrorCode::InvalidXml);
    assert_eq!(e3.detail.as_deref(), Some("inconsistent_cell_ref"));
}

#[test]
fn regression_truncated_shared_strings_and_duplicate_rels_rejected() {
    let wb = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_REL}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let dup_rels = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId1" Type="{NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#
    );
    let sheet = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><worksheet xmlns="{NS_MAIN}"><sheetData/></worksheet>"#
    );
    let z_rels = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", dup_rels.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ]);
    let e_rels = read_xlsx_sheet(&z_rels).unwrap_err();
    assert_eq!(e_rels.code, ErrorCode::InvalidXml);
    assert_eq!(e_rels.detail.as_deref(), Some("duplicate_relationship_id"));

    let rels = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><Relationships xmlns="{NS_PKG}"><Relationship Id="rId1" Type="{NS_REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{NS_REL}/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#
    );
    let bad_sst =
        format!(r#"<?xml version="1.0" encoding="utf-8"?><sst xmlns="{NS_MAIN}"><si><t>Unclosed"#);
    let z_sst = build_zip(&[
        RawZipEntry::deflated("xl/workbook.xml", wb.as_bytes()),
        RawZipEntry::deflated("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        RawZipEntry::deflated("xl/sharedStrings.xml", bad_sst.as_bytes()),
        RawZipEntry::deflated("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ]);
    let e_sst = read_xlsx_sheet(&z_sst).unwrap_err();
    assert_eq!(e_sst.code, ErrorCode::InvalidXml);
}

#[test]
fn regression_provider_url_strict_validation() {
    let scheme = "https";
    let base_domain = concat!("chess-results", ".com");
    for bad in [
        format!("{scheme}://{base_domain}/tnr123garbage.aspx"),
        format!("{scheme}://{base_domain}/tnr123.html"),
        format!("{scheme}://{base_domain}:99999/tnr123.aspx"),
        format!("{scheme}://{base_domain}:abc/tnr123.aspx"),
        format!("{scheme}://{base_domain}/tnr123.aspx?art=wat"),
        format!("{scheme}://{base_domain}/tnr123.aspx?art=2&art=9"),
        format!("{scheme}://{base_domain}/tnr123.aspx?art=99"),
        format!("{scheme}://{base_domain}/tnr123.aspx?rd=0"),
        format!("{scheme}://{base_domain}/tnr123.aspx?lan=-1"),
        format!("{scheme}://{base_domain}/tnr123.aspx?lan=0&lan=1"),
        format!("{scheme}://{base_domain}/tnr123.aspx?lan=invalid"),
    ] {
        let err = parse_chess_results_url(&bad).unwrap_err();
        assert_eq!(
            err.code,
            ErrorCode::InvalidInput,
            "expected InvalidInput for {bad}"
        );
    }
    let ok_ref = parse_chess_results_url(&format!(
        "{scheme}://s1.{base_domain}:443/tnr1470206.aspx?art=2&ART=2&rd=1&lan=1"
    ))
    .unwrap();
    assert_eq!(ok_ref.tnr, "1470206");
    assert_eq!(ok_ref.art, 2);
    assert_eq!(ok_ref.round, Some(1));
    // Authorized real provider captures establish lan=0 is valid. Synthetic ID
    // and URL here avoid publishing fixture identities.
    let zero =
        parse_chess_results_url(&format!("{scheme}://{base_domain}/tnr123.aspx?art=1&lan=0"))
            .unwrap();
    assert_eq!(zero.language, 0);
    assert!(
        build_chess_results_export_url(&zero)
            .unwrap()
            .contains("lan=0&")
    );
    assert_eq!(
        parse_chess_results_url(&format!("{scheme}://{base_domain}/tnr123.aspx?art=1"))
            .unwrap()
            .language,
        1
    );
}

#[test]
fn deterministic_property_and_fuzz_smoke() {
    let base_domain = concat!("chess-results", ".com");
    let mut seed: u64 = 0x5EED_F00D_1234_5678;
    for case in 0..256u32 {
        let len = (seed % 2048) as usize;
        let mut buf = Vec::with_capacity(len + 4);
        if case % 4 == 0 {
            buf.extend_from_slice(b"PK\x03\x04");
        }
        for _ in 0..len {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            buf.push((seed & 0xFF) as u8);
        }
        let _ = read_xlsx_sheet(&buf);

        let url_candidate = format!(
            "https://{base_domain}/tnr{}?art={}&rd={}",
            case,
            if case % 7 == 0 { "wat" } else { "2" },
            if case % 11 == 0 { "0" } else { "1" }
        );
        let _ = parse_chess_results_url(&url_candidate);
    }
}

#[test]
fn regression_multilingual_bilingual_and_rating_identity_columns() {
    // Synthetic, independently constructed from documented provider column roles.
    let starting = build_xlsx_from_rows(&[
        vec!["Synthetic starting rank"],
        vec!["No.", "Name", "ID", "FideID", "Rtg", "RtgI", "RtgN"],
        vec!["1", "Example, A", "213", "987654", "2450", "2440", "2460"],
    ]);
    let list = parse_xlsx_starting_list(&starting).unwrap();
    assert_eq!(list.rows[0].fide_id.as_deref(), Some("987654"));
    assert_eq!(list.rows[0].rating.as_deref(), Some("2450"));
    assert_eq!(
        list.rows[0].values,
        vec![Some("213".into()), Some("2440".into()), Some("2460".into())]
    );
    assert_eq!(
        list.columns
            .iter()
            .map(|c| c.key.as_str())
            .collect::<Vec<_>>(),
        ["extra2", "extra5", "extra6"]
    );

    let standings = build_xlsx_from_rows(&[
        vec!["De la base de datos de torneos"],
        vec!["Clasificación sintética"],
        vec!["Última actualización 2026/01/01"],
        vec!["Rk.", "No.Ini.", "Nombre", "Elo", "RtgI", "RtgN", "Des 1"],
        vec!["1", "8", "Example, A", "2450", "2440", "2460", "5.5"],
        vec!["Desempate1: points (game-points)"],
    ]);
    let table = parse_xlsx_standings(&standings).unwrap();
    assert_eq!(table.title.as_deref(), Some("Clasificación sintética"));
    assert_eq!(table.rows[0].start_no.as_deref(), Some("8"));
    assert_eq!(table.rows[0].game_points.as_deref(), Some("5.5"));
    assert_eq!(
        table
            .columns
            .iter()
            .map(|c| c.key.as_str())
            .collect::<Vec<_>>(),
        ["rtg", "extra4", "extra5"]
    );
    assert_eq!(table.rows[0].values.len(), table.columns.len());

    let team = build_xlsx_from_rows(&[
        vec!["Synthetic team standings"],
        vec!["Rk.", "Team", "Team", "Anz", "Wtg1", "Wtg2"],
        vec!["1", "Example Team", "地方隊", "3", "5", "10.5"],
        vec!["Wtg1: Matchpunkte (2, 1, 0)"],
        vec!["Wtg2: Spielepunkte"],
    ]);
    let table = parse_xlsx_standings(&team).unwrap();
    assert_eq!(table.kind, EventKind::Team);
    assert_eq!(table.rows[0].name, "Example Team");
    assert_eq!(table.rows[0].match_points.as_deref(), Some("5"));
    assert_eq!(table.rows[0].game_points.as_deref(), Some("10.5"));
    assert_eq!(table.rows[0].values[0].as_deref(), Some("地方隊"));
    assert_eq!(table.columns[0].key, "extra2");
    let ambiguous = build_xlsx_from_rows(&[
        vec!["Rk.", "Team", "Name", "Pts."],
        vec!["1", "Team A", "Player A", "2"],
    ]);
    assert_eq!(
        parse_xlsx_standings(&ambiguous).unwrap_err().code,
        ErrorCode::ShapeChanged
    );
}

#[test]
fn regression_bilingual_team_and_shifted_board_pairings_and_inline_color() {
    let team = build_xlsx_from_rows(&[
        vec!["Round 1"],
        vec![
            "No.", "SNo", "Team", "Team", "MP", "Res.", ":", "Res.", "MP", "Team", "Team", "SNo",
        ],
        vec![
            "1",
            "11",
            "地方甲",
            "Example A",
            "2",
            "2",
            ":",
            "0",
            "0",
            "Example B",
            "地方乙",
            "12",
        ],
    ]);
    let board = build_xlsx_from_rows(&[
        vec!["Round 1"],
        vec![
            "Bo.",
            "11",
            "Example A",
            "Rtg",
            "",
            "-",
            "12",
            "Example B",
            "Rtg",
            "",
            "2 : 0",
        ],
        vec![
            "1/1",
            "IM+",
            "Example One (w)",
            "2200",
            "",
            "-",
            "FM",
            "Example Two (b)",
            "2150",
            "",
            "1 - 0",
        ],
        vec![
            "1/2",
            "",
            "Example Three (b)",
            "2000",
            "",
            "-",
            "",
            "Example Four (w)",
            "1950",
            "",
            "1 - 0",
        ],
    ]);
    let mut teams = parse_xlsx_team_pairings(&team).unwrap();
    let boards = parse_xlsx_board_pairings(&board).unwrap();
    assert_eq!(teams.rounds[0].rows[0].white_team, "Example A");
    assert_eq!(teams.rounds[0].rows[0].black_team, "Example B");
    assert_eq!(
        boards.rounds[0].rows[0].boards[0].home_title.as_deref(),
        Some("IM+")
    );
    assert_eq!(
        boards.rounds[0].rows[0].boards[0].away_rating.as_deref(),
        Some("2150")
    );
    assert_eq!(
        boards.rounds[0].rows[0].boards[1].white_name.as_deref(),
        Some("Example Four")
    );
    assert_eq!(
        merge_pairings_with_boards(&mut teams, &boards).matched_matches,
        1
    );
    let history = build_xlsx_from_rows(&[
        vec!["Name", "Example, A"],
        vec!["Rd.", "Bo.", "Name", "Res."],
        vec!["1", "1", "Example B", "w 1"],
        vec!["2", "1", "Example C", "s ½"],
    ]);
    let table = parse_xlsx_player_history(&history).unwrap();
    assert_eq!(table.player_name.as_deref(), Some("Example, A"));
    assert_eq!(table.rows[0].color, BoardColor::White);
    assert_eq!(table.rows[0].result.as_deref(), Some("1"));
    assert_eq!(table.rows[1].color, BoardColor::Black);
    assert_eq!(table.rows[1].result.as_deref(), Some("½"));
}

#[test]
fn official_unpaired_is_not_a_bye_or_a_game_score() {
    use plyresults::TableKind;
    use plyresults::tournament::*;
    let xlsx = build_xlsx_from_rows(&[
        vec!["Pairings/Results"],
        vec!["Round 8 on 2026/12/31 at 12.00 PM"],
        vec![
            "Bo.", "", "White", "Rtg", "Pts.", "Result ", "Pts.", "", "Black", "Rtg",
        ],
        vec![
            "1",
            "",
            "Player A",
            "1500",
            "3½",
            "0",
            "",
            "",
            "not paired",
            "",
        ],
        vec![
            "2",
            "",
            "Player B",
            "1500",
            "3½",
            "0",
            "",
            "",
            "nicht gepaart",
            "",
        ],
        vec![
            "3",
            "",
            "Player C",
            "1500",
            "3½",
            "0",
            "",
            "",
            "без пары",
            "",
        ],
        vec!["4", "", "Player D", "1500", "3½", "", "", "", "", ""],
        vec!["5", "", "Player E", "1500", "3½", "1", "", "", "bye", ""],
        vec![
            "6", "", "Player F", "1500", "3½", "", "3½", "", "Player G", "1500",
        ],
        vec![
            "7", "", "Player H", "1500", "3½", "0 - 1", "3½", "", "Player I", "1500",
        ],
        vec![
            "8", "", "Player J", "1500", "3½", "- - +", "3½", "", "Player K", "1500",
        ],
    ]);
    let t = parse_xlsx_individual_pairings(&xlsx).unwrap();
    let rows = &t.rounds[0].rows;
    assert_eq!(rows.len(), 8);
    for row in &rows[..3] {
        assert_eq!(row.status, PairingStatus::Unpaired);
        assert_eq!(row.black_name, None);
        assert!(row.black_raw_label.is_some());
        assert_eq!(row.result.as_deref(), Some("0")); // source lexeme only
    }
    assert_eq!(rows[3].status, PairingStatus::Unknown);
    assert_eq!(rows[4].status, PairingStatus::Bye);
    assert_eq!(rows[5].status, PairingStatus::Unplayed);
    assert_eq!(rows[6].status, PairingStatus::Played);
    assert_eq!(rows[7].status, PairingStatus::Forfeit);
    let snapshot = parse_tournament_xlsx(
        &xlsx,
        Some(TableKind::IndividualPairings),
        &ChessResultsContext::default(),
        &ParseLimits::default(),
    )
    .unwrap();
    let TournamentView::Pairings { rounds, .. } = snapshot.view else {
        panic!()
    };
    let games = &rounds[0].games;
    for g in &games[..3] {
        assert_eq!(g.status, GameStatus::Unpaired);
        assert_eq!(g.second.participant, Fact::NotApplicable);
        assert_eq!(g.second.color, Fact::NotApplicable);
        assert!(matches!(g.second.raw_label, Fact::Value(_)));
        assert_eq!(g.result, Fact::Value("0".into()));
        assert_eq!(g.outcome, Fact::NotApplicable);
    }
    assert_eq!(games[3].status, GameStatus::Unknown);
    assert_eq!(games[3].second.participant, Fact::Missing);
    assert_eq!(games[3].outcome, Fact::Missing);
    assert_eq!(games[4].status, GameStatus::Bye);
    assert_eq!(games[5].status, GameStatus::Unplayed);
    assert_eq!(games[6].outcome, Fact::Value(GameOutcome::BlackWin));
    assert_eq!(games[7].status, GameStatus::Forfeit);
}

#[test]
fn legacy_provider_tno_is_canonicalized_only_on_exact_allowed_path() {
    let url = "https://s1.chess-results.com/tnrWZ.aspx?lan=10&turdet=ALL&SNode=S0&tno=123456";
    let r = parse_chess_results_url(url).unwrap();
    assert_eq!(r.tnr, "123456");
    assert_eq!(r.language, 10);
    let export = build_chess_results_export_url(&r).unwrap();
    assert!(export.starts_with("https://chess-results.com/tnr123456.aspx?"));
    assert!(!export.contains("tno="));
    for bad in [
        "https://evil.test/tnrWZ.aspx?tno=123",
        "https://chess-results.com/tnrWZ.aspx",
        "https://chess-results.com/tnrWZ.aspx?tno=0",
        "https://chess-results.com/tnrWZ.aspx?tno=12&tno=12",
        "https://chess-results.com/tnrWZ.aspx?tno=12&TNO=34",
        "https://chess-results.com/tnrWZ.aspx?tno=12%33",
        "https://chess-results.com/tnrWZ.aspx/other?tno=12",
        "https://chess-results.com/tnr123.aspx?tno=456",
    ] {
        assert!(parse_chess_results_url(bad).is_err(), "{bad}");
    }
}
