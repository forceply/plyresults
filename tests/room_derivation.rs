#![cfg(feature = "room-json")]
use plyresults::{BoardColor, ErrorCode, PairingStatus, room::*};
const IND: &[u8] = include_bytes!("../fixtures/room/individual.json");
const TEAM: &[u8] = include_bytes!("../fixtures/room/team.json");
const BAD: &[u8] = include_bytes!("../fixtures/room/ambiguous.json");
fn derive(bytes: &[u8]) -> DerivedRoomTables {
    derive_chesscom_room_json(bytes, &RoomLimits::default()).unwrap()
}
#[test]
fn individual_identity_status_and_scope() {
    let t = derive(IND);
    assert!(!t.derivation.authoritative);
    assert!(t.derivation.complete_scope);
    assert_eq!(t.derivation.start_ms, Some(1769941800000));
    assert_eq!(t.standings.rows.len(), 3);
    assert_eq!(t.standings.rows[0].name, "Alex");
    assert_eq!(t.standings.rows[0].fide_id.as_deref(), Some("101"));
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("1"));
    assert!(
        t.standings
            .rows
            .iter()
            .any(|r| r.fide_id.as_deref() == Some("102") && r.game_points.as_deref() == Some("0"))
    );
    assert!(t.starting_list.rows.iter().all(|r| r.start_no.is_none()));
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "duplicate_display_name")
    );
    let RoomPairings::Individual(p) = t.pairings else {
        panic!()
    };
    assert_eq!(p.rounds.len(), 2);
    assert_eq!(p.rounds[0].rows[1].status, PairingStatus::Bye);
    assert_eq!(p.rounds[1].rows[0].status, PairingStatus::Unplayed);
}
#[test]
fn team_alternating_colors_partial_points() {
    let t = derive(TEAM);
    assert!(!t.derivation.complete_scope);
    assert_eq!(t.standings.rows[0].name, "North");
    assert_eq!(t.standings.rows[0].match_points.as_deref(), Some("3"));
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("3"));
    assert_eq!(t.standings.rows[1].match_points.as_deref(), Some("0"));
    let RoomPairings::Team(p) = t.pairings else {
        panic!()
    };
    let first = &p.rounds[0].rows[0];
    assert_eq!(first.result.as_deref(), Some("2 : 0"));
    assert_eq!(first.boards[1].home_name, "c");
    assert_eq!(first.boards[1].home_color, BoardColor::Black);
    assert_eq!(first.boards[1].white_name.as_deref(), Some("d"));
    let second = &p.rounds[1].rows[0];
    assert_eq!(second.white_mp, None);
    assert_eq!(second.result.as_deref(), Some("1 : 0"));
    assert_eq!(second.status, PairingStatus::Unplayed);
    assert!(t.warnings.iter().any(|w| w.code == "partial_team_match"));
}
#[test]
fn bounds_and_adversarial() {
    assert_eq!(
        derive_chesscom_room_json(BAD, &RoomLimits::default())
            .unwrap_err()
            .detail
            .as_deref(),
        Some("conflicting_duplicate_game")
    );
    assert_eq!(
        derive_chesscom_room_json(
            IND,
            &RoomLimits {
                max_json_bytes: 3,
                ..Default::default()
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
    assert_eq!(
        derive_chesscom_room_json(
            IND,
            &RoomLimits {
                max_players: 2,
                ..Default::default()
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
    assert_eq!(
        derive_chesscom_room_json(
            IND,
            &RoomLimits {
                max_projected_bytes: 5,
                ..Default::default()
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
    assert_eq!(
        derive_chesscom_room_json(b"{", &RoomLimits::default())
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );
}
#[test]
fn missing_rounds_and_unrecognized_results_are_not_invented() {
    let t=derive(br#"{"rounds":[{"id":"official","name":"Round 1"}],"games":[{"id":1,"roundId":"missing","white":{"username":"a"},"black":{"username":"b"},"result":"weird"}]}"#);
    assert!(
        t.schedule
            .entries
            .iter()
            .any(|r| r.round.is_none() && r.label.as_deref() == Some("missing"))
    );
    let RoomPairings::Individual(p) = t.pairings else {
        panic!()
    };
    let row = &p.rounds[1].rows[0];
    assert_eq!(row.result.as_deref(), Some("weird"));
    assert_eq!(row.status, PairingStatus::Unplayed);
    assert!(t.warnings.iter().any(|w| w.code == "unknown_result"));
}

#[test]
fn invalid_scoring_and_unresolved_affiliation_preserve_board_facts() {
    let t=derive(br#"{"eventType":"team-swiss","scoring":"not-known","expectedBoards":1,"games":[{"table":1,"board":1,"white":{"username":"a"},"black":{"username":"b"},"whiteTeam":"North","blackTeam":"South","result":"1-0"},{"table":2,"board":1,"white":{"username":"c"},"black":{"username":"d"},"whiteTeam":"North","result":"0-1"}]}"#);
    assert!(t.standings.rows.iter().all(|r| r.match_points.is_none()));
    assert!(t.warnings.iter().any(|w| w.code == "unknown_match_scoring"));
    assert!(t.warnings.iter().any(|w| w.code == "unresolved_team"));
    let RoomPairings::Team(p) = t.pairings else {
        panic!()
    };
    assert_eq!(p.rounds[0].rows.len(), 2);
    assert_eq!(p.rounds[0].rows[1].boards[0].result.as_deref(), Some("0-1"));
    assert!(p.rounds[0].rows[1].black_team.is_empty());
    assert!(p.rounds[0].rows[1].white_pts.is_none());
}

#[test]
fn roster_affiliation_accounts_for_alternating_color_when_game_echoes_match_labels() {
    let t=derive(br#"{"eventType":"team-swiss","expectedBoards":2,"players":[{"username":"a","team":"North"},{"username":"b","team":"South"},{"username":"c","team":"North"},{"username":"d","team":"South"}],"games":[{"table":1,"board":1,"white":{"username":"a"},"black":{"username":"b"},"whiteTeam":"North","blackTeam":"South","result":"1-0"},{"table":1,"board":2,"white":{"username":"d"},"black":{"username":"c"},"whiteTeam":"North","blackTeam":"South","result":"0-1"}]}"#);
    let RoomPairings::Team(p) = t.pairings else {
        panic!()
    };
    assert_eq!(p.rounds[0].rows[0].result.as_deref(), Some("2 : 0"));
    assert_eq!(p.rounds[0].rows[0].boards[1].home_color, BoardColor::Black);
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "conflicting_team_affiliation")
    );
}

#[test]
fn lean_and_full_tables_are_identical_for_shared_contract() {
    for bytes in [IND, TEAM] {
        let full = derive(bytes);
        let core = derive_chesscom_room_core_json(bytes, &RoomLimits::default()).unwrap();
        assert_eq!(core.standings, full.standings);
        assert_eq!(core.pairings, full.pairings);
        assert_eq!(core.derivation, full.derivation);
        assert_eq!(core.warnings, full.warnings);
    }
}

#[test]
fn zero_fide_does_not_merge_players_and_named_round_is_not_numbered() {
    let t=derive(br#"{"rounds":[{"id":"r","name":"Semifinal"}],"players":[{"username":"a","name":"Same","fideId":0},{"username":"b","name":"Same","fideId":"0"}],"games":[{"id":1,"roundId":"r","white":{"username":"a","fideId":0},"black":{"username":"b","fideId":0},"result":"1-0"}]}"#);
    assert_eq!(t.standings.rows.len(), 2);
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("1"));
    assert_eq!(t.standings.rows[1].game_points.as_deref(), Some("0"));
    assert_eq!(t.schedule.entries[0].round, None);
    assert_eq!(t.schedule.entries[0].label.as_deref(), Some("Semifinal"));
    assert!(t.warnings.iter().any(|w| w.code == "round_number_unknown"));
}

#[test]
fn padded_numeric_game_reference_matches_only_a_published_unique_round_number() {
    let t=derive(br#"{"rounds":[{"id":"r001","name":"Round 1"},{"id":"r002","name":"Round 2"}],"games":[{"id":1,"roundSlug":"01","white":{"username":"a"},"black":{"username":"b"},"result":"1-0"}]}"#);
    let RoomPairings::Individual(p) = t.pairings else {
        panic!()
    };
    assert_eq!(p.rounds.len(), 2);
    assert_eq!(p.rounds[0].rows.len(), 1);
    assert!(p.rounds[1].rows.is_empty());
    let bad=br#"{"rounds":[{"id":"one","name":"Round 1"},{"id":"two","name":"Round 1"}],"games":[{"id":1,"roundSlug":"01","white":{"username":"a"},"black":{"username":"b"},"result":"1-0"}]}"#;
    assert_eq!(
        derive_chesscom_room_json(bad, &RoomLimits::default())
            .unwrap_err()
            .detail
            .as_deref(),
        Some("ambiguous_round_reference")
    );
}

#[test]
fn events_swiss_bye_override_and_elo_drift() {
    let bytes = include_bytes!("../fixtures/room/events-swiss-bye-override.json");
    let t = derive(bytes);
    assert_eq!(t.standings.kind, plyresults::EventKind::Player);
    assert_eq!(
        t.standings.title.as_deref(),
        Some("Synthetic Events Championship - Open")
    );
    assert_eq!(t.derivation.website, None);
    assert!(!t.derivation.authoritative);
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "tiebreaks_override_applied")
    );
    assert!(
        !t.warnings
            .iter()
            .any(|w| w.code == "unresolved_player_identity")
    );
    assert!(t.standings.match_points_meaning.is_none());
    // 3 players tie at 2 points (1 bye point + 1 played win each, SB 2 excluding byes).
    // tiebreaksOverride orders 202 (Beta), 201 (Alpha), 203 (Gamma).
    assert_eq!(t.standings.rows.len(), 3);
    assert_eq!(t.starting_list.rows.len(), 3);
    assert!(t.standings.rows.iter().all(|r| r.match_points.is_none()));
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.name.to_lowercase() != "bye")
    );
    let names: Vec<_> = t.standings.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["Player Beta", "Player Alpha", "Player Gamma"]);
    assert_eq!(t.standings.rows[0].rank.as_deref(), Some("1"));
    assert_eq!(t.standings.rows[1].rank.as_deref(), Some("2"));
    assert_eq!(t.standings.rows[2].rank.as_deref(), Some("3"));
    assert!(!t.standings.rows[0].rank_shared);
    // Game points include bye point (2); SB excludes bye (2); wins excludes bye (1).
    for row in &t.standings.rows {
        assert_eq!(row.game_points.as_deref(), Some("2"));
        assert_eq!(row.values[0].as_deref(), Some("2"));
        assert_eq!(row.values[1].as_deref(), Some("1"));
    }
    // Numeric round slugs derive Round 1..3
    let rounds: Vec<_> = t
        .schedule
        .entries
        .iter()
        .map(|r| r.round.as_deref())
        .collect();
    assert_eq!(rounds, vec![Some("1"), Some("2"), Some("3")]);
    let RoomPairings::Individual(p) = t.pairings else {
        panic!("expected individual pairings")
    };
    let bye_rows: Vec<_> = p
        .rounds
        .iter()
        .flat_map(|r| &r.rows)
        .filter(|row| row.status == PairingStatus::Bye)
        .collect();
    assert_eq!(bye_rows.len(), 3);
    assert!(
        bye_rows
            .iter()
            .all(|r| r.black_name.is_none() && r.black_rating.is_none())
    );
}

#[test]
fn events_id_only_knockout_withholds_ranks_and_handles_board_zero() {
    let bytes = include_bytes!("../fixtures/room/events-id-only-knockout.json");
    let t = derive(bytes);
    assert_eq!(t.standings.kind, plyresults::EventKind::Player);
    assert_eq!(
        t.standings.title.as_deref(),
        Some("Synthetic ID-Only Knockout")
    );
    assert_eq!(t.standings.rows.len(), 3);
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.rank.is_none() && !r.rank_shared)
    );
    assert!(t.standings.rows.iter().all(|r| r.match_points.is_none()));
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "format_ranking_not_derived")
    );
    assert_eq!(t.standings.rows[0].name, "Squad One");
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("1½"));
    assert_eq!(t.standings.rows[1].name, "Squad Two");
    assert_eq!(t.standings.rows[1].game_points.as_deref(), Some("½"));
    assert_eq!(t.standings.rows[2].name, "Squad Three");
    assert_eq!(t.standings.rows[2].game_points.as_deref(), Some("0"));
    let labels: Vec<_> = t
        .schedule
        .entries
        .iter()
        .map(|r| r.label.as_deref())
        .collect();
    assert_eq!(labels, vec![Some("01-01"), Some("02-01"), Some("01-02")]);
}

#[test]
fn events_match_with_federation_codes_stays_individual() {
    let bytes = include_bytes!("../fixtures/room/events-match-federations.json");
    let t = derive(bytes);
    assert_eq!(t.standings.kind, plyresults::EventKind::Player);
    assert_eq!(
        t.derivation.website.as_deref(),
        Some("https://example.org/event")
    );
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.rank.is_none() && r.match_points.is_none())
    );
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "format_ranking_not_derived")
    );
    let one = t
        .standings
        .rows
        .iter()
        .find(|r| r.name == "Contender One")
        .unwrap();
    let two = t
        .standings
        .rows
        .iter()
        .find(|r| r.name == "Contender Two")
        .unwrap();
    assert_eq!(two.game_points.as_deref(), Some("1½"));
    assert_eq!(one.game_points.as_deref(), Some("½"));
}

#[test]
fn events_team_match_parses_fractional_game_scoring() {
    let bytes = include_bytes!("../fixtures/room/events-team-match-scoring.json");
    let t = derive(bytes);
    assert_eq!(t.standings.kind, plyresults::EventKind::Team);
    assert_eq!(
        t.derivation.scoring_basis,
        "assumed 2-1-0 (game scoring 1-1/2)"
    );
    assert!(t.warnings.iter().any(|w| w.code == "assumed_match_scoring"));
    assert!(!t.warnings.iter().any(|w| w.code == "unknown_match_scoring"));
    assert_eq!(t.standings.rows.len(), 2);
    assert_eq!(t.standings.rows[0].name, "TEA");
    assert_eq!(t.standings.rows[0].match_points.as_deref(), Some("2"));
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("1½"));
    assert_eq!(t.standings.rows[1].name, "TEB");
    assert_eq!(t.standings.rows[1].match_points.as_deref(), Some("0"));
    assert_eq!(t.standings.rows[1].game_points.as_deref(), Some("½"));
}

#[test]
fn events_team_match_duplicate_board_withholds_match_points() {
    let raw = br#"{"room":{"id":5,"name":"Dup Board Match","eventType":"team-match","scoring":"1-1/2","expectedBoards":2},"rounds":[{"id":1,"roomId":5,"slug":"01-01"}],"games":[{"id":10,"roomId":5,"roundId":1,"table":3,"board":3,"whiteTeam":"TEA","blackTeam":"TEB","result":"1-0","whiteId":1,"blackId":2,"white":{"id":1,"name":"A1"},"black":{"id":2,"name":"B1"}},{"id":11,"roomId":5,"roundId":1,"table":3,"board":3,"whiteTeam":"TEA","blackTeam":"TEB","result":"1-0","whiteId":3,"blackId":4,"white":{"id":3,"name":"A2"},"black":{"id":4,"name":"B2"}}]}"#;
    let t = derive(raw);
    assert_eq!(
        t.derivation.scoring_basis,
        "assumed 2-1-0 (game scoring 1-1/2)"
    );
    assert!(t.warnings.iter().any(|w| w.code == "duplicate_match_board"));
    assert!(t.standings.rows.iter().all(|r| r.match_points.is_none()));
    assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("2"));
}

#[test]
fn scoring_formats_forfeits_null_bye_and_validation_edges() {
    // 1-½ game scoring works; 1-1/3 and 1-2 rejected as unknown_match_scoring
    let half_sym = derive(r#"{"name":"T","eventType":"team-match","scoring":"1-½","expectedBoards":1,"rounds":[{"id":1,"slug":"01"}],"games":[{"id":1,"roundId":1,"table":1,"board":1,"whiteTeam":"X","blackTeam":"Y","result":"1-0f","white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"}}]}"#.as_bytes());
    assert_eq!(
        half_sym.derivation.scoring_basis,
        "assumed 2-1-0 (game scoring 1-½)"
    );
    assert_eq!(
        half_sym.standings.rows[0].match_points.as_deref(),
        Some("2")
    );
    let RoomPairings::Team(tp) = half_sym.pairings else {
        panic!()
    };
    assert_eq!(
        tp.rounds[0].rows[0].boards[0].status,
        PairingStatus::Forfeit
    );

    for bad_scoring in ["1-1/3", "1-2", "1.123-0.5-0"] {
        let j = format!(
            r#"{{"name":"T","eventType":"team-match","scoring":"{bad_scoring}","expectedBoards":1,"games":[{{"id":1,"table":1,"board":1,"whiteTeam":"X","blackTeam":"Y","result":"1-0","white":{{"id":1,"name":"A"}},"black":{{"id":2,"name":"B"}}}}]}}"#
        );
        let t = derive(j.as_bytes());
        assert_eq!(t.derivation.scoring_basis, "unknown", "for {bad_scoring}");
        assert!(t.warnings.iter().any(|w| w.code == "unknown_match_scoring"));
    }

    // 0f-0f double forfeit awards 0 to both; null black bye side accepted cleanly
    let forfeits = derive(br#"{"name":"F","eventType":"swiss","rounds":[{"id":1,"slug":"01"}],"games":[{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"result":"0f-0f"},{"id":2,"roundId":1,"white":{"id":3,"name":"C"},"black":null,"status":"bye","result":""},{"id":3,"roundId":1,"white":{"id":4,"name":"D"},"black":{"id":5,"name":"E"},"result":"0-1f"}]}"#);
    assert_eq!(
        forfeits
            .standings
            .rows
            .iter()
            .find(|r| r.name == "E")
            .unwrap()
            .game_points
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        forfeits
            .standings
            .rows
            .iter()
            .find(|r| r.name == "A")
            .unwrap()
            .game_points
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        forfeits
            .standings
            .rows
            .iter()
            .find(|r| r.name == "B")
            .unwrap()
            .game_points
            .as_deref(),
        Some("0")
    );
    assert_eq!(
        forfeits
            .standings
            .rows
            .iter()
            .find(|r| r.name == "C")
            .unwrap()
            .game_points
            .as_deref(),
        Some("0")
    );

    // Invalid tiebreaksOverride (inversion, duplicate, unknown ID) is ignored safely
    for bad_ov in ["2\n1", "1\n1", "1\n999"] {
        let j = format!(
            r#"{{"name":"O","eventType":"round-robin","tiebreaksOverride":{bad_ov:?},"rounds":[{{"id":1,"slug":"01"}}],"games":[{{"id":1,"roundId":1,"whiteId":1,"blackId":2,"white":{{"id":1,"name":"W"}},"black":{{"id":2,"name":"L"}},"result":"1-0"}}]}}"#
        );
        let t = derive(j.as_bytes());
        assert!(
            t.warnings
                .iter()
                .any(|w| w.code == "tiebreaks_override_ignored"),
            "for {bad_ov}"
        );
        assert!(
            !t.warnings
                .iter()
                .any(|w| w.code == "tiebreaks_override_applied")
        );
        assert_eq!(t.standings.rows[0].name, "W");
    }

    // Mismatched roomId, whiteId != white.id, and conflicting id->fideId are hard errors
    assert_eq!(
        derive_chesscom_room_json(
            br#"{"room":{"id":10,"name":"R"},"rounds":[{"id":1,"roomId":11,"slug":"01"}],"games":[]}"#,
            &RoomLimits::default()
        ).unwrap_err().detail.as_deref(),
        Some("conflicting_room_id")
    );
    assert_eq!(
        derive_chesscom_room_json(
            br#"{"room":{"id":10,"name":"R"},"rounds":[{"id":1,"roomId":10,"slug":"01"}],"games":[{"id":1,"roomId":99,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"}}]}"#,
            &RoomLimits::default()
        ).unwrap_err().detail.as_deref(),
        Some("conflicting_room_id")
    );
    assert_eq!(
        derive_chesscom_room_json(
            br#"{"name":"R","games":[{"id":1,"whiteId":1,"white":{"id":2,"name":"A"},"black":{"id":3,"name":"B"}}]}"#,
            &RoomLimits::default()
        ).unwrap_err().detail.as_deref(),
        Some("conflicting_player_identity")
    );
    assert_eq!(
        derive_chesscom_room_json(
            br#"{"name":"R","games":[{"id":1,"white":{"id":1,"fideId":111},"black":{"id":2,"fideId":222}},{"id":2,"white":{"id":1,"fideId":333},"black":{"id":2,"fideId":222}}]}"#,
            &RoomLimits::default()
        ).unwrap_err().detail.as_deref(),
        Some("conflicting_player_identity")
    );
}

#[test]
fn username_only_admission_merges_case_and_preserves_distinct_namespaces() {
    let room = br#"{"players":[{"username":"Alpha","name":"Same"},{"username":"beta","name":"Same"}],"games":[{"id":1,"white":{"username":"ALPHA"},"black":{"username":"BETA"},"result":"1-0"}]}"#;
    let t = derive(room);
    assert_eq!(t.starting_list.rows.len(), 2);
    assert_eq!(t.standings.rows.len(), 2);
    assert!(
        t.standings
            .rows
            .iter()
            .any(|r| r.game_points.as_deref() == Some("1"))
    );
    assert!(
        t.standings
            .rows
            .iter()
            .any(|r| r.game_points.as_deref() == Some("0"))
    );
    let conflicting = br#"{"players":[{"username":"Alpha","id":1}],"games":[{"id":1,"white":{"username":"ALPHA","id":2},"black":{"username":"BETA"},"result":"1-0"}]}"#;
    assert_eq!(
        derive_chesscom_room_json(conflicting, &RoomLimits::default())
            .unwrap_err()
            .detail
            .as_deref(),
        Some("conflicting_player_identity")
    );
}
