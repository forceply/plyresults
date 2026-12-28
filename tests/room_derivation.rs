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
