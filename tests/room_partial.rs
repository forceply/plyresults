use plyresults::{ErrorCode, room::*};

fn player(id: &str, team: Option<&str>) -> ChessComPlayer {
    ChessComPlayer {
        username: id.into(),
        name: Some(id.into()),
        team: team.map(str::to_owned),
        ..Default::default()
    }
}
fn game(
    id: &str,
    round: &str,
    w: ChessComPlayer,
    b: ChessComPlayer,
    result: &str,
) -> ChessComRoomGame {
    ChessComRoomGame {
        id: Some(id.into()),
        round_id: Some(round.into()),
        white: w,
        black: b,
        result: Some(result.into()),
        ..Default::default()
    }
}
fn round(id: &str, slug: &str) -> ChessComRound {
    ChessComRound {
        id: Some(id.into()),
        slug: Some(slug.into()),
        name: Some(id.into()),
        ..Default::default()
    }
}

#[test]
fn partial_preserves_valid_games_and_every_conflicting_occurrence() {
    let a = player("A", None);
    let b = player("B", None);
    let c = player("C", None);
    let valid = game("ok", "unique", a.clone(), b.clone(), "1-0");
    let mut clash = game("duplicate", "unique", a.clone(), c.clone(), "1-0");
    let clash1 = clash.clone();
    clash.result = Some("0-1".into());
    let ambiguous = game("amb", "same", b.clone(), c.clone(), "1-0");
    let self_game = game("self", "unique", a.clone(), a.clone(), "1-0");
    let room = ChessComRoom {
        event_type: Some("swiss".into()),
        complete: Some(true),
        players: vec![a, b, c],
        rounds: vec![
            round("unique", "r1"),
            round("r2", "same"),
            round("r3", "same"),
        ],
        games: vec![clash1, valid.clone(), ambiguous, clash, self_game, valid],
        ..Default::default()
    };
    assert_eq!(
        derive_chesscom_room_core(&room, &RoomLimits::default())
            .unwrap_err()
            .code,
        ErrorCode::InvalidInput
    );
    let out = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(out.observed, room);
    assert_eq!(
        out.accepted_occurrences + out.quarantined.len(),
        room.games.len()
    );
    assert_eq!(out.coalesced_occurrences, vec![5]);
    assert_eq!(
        out.quarantined,
        vec![
            QuarantinedRoomGame {
                occurrence_index: 0,
                reason: RoomConflict::ConflictingDuplicateGame
            },
            QuarantinedRoomGame {
                occurrence_index: 2,
                reason: RoomConflict::AmbiguousRoundReference
            },
            QuarantinedRoomGame {
                occurrence_index: 3,
                reason: RoomConflict::ConflictingDuplicateGame
            },
            QuarantinedRoomGame {
                occurrence_index: 4,
                reason: RoomConflict::SelfPairing
            },
        ]
    );
    assert!(!out.tables.derivation.complete_scope);
    assert!(!out.tables.derivation.authoritative);
    let RoomPairings::Individual(pairings) = out.tables.pairings else {
        panic!("individual")
    };
    assert_eq!(pairings.rounds.len(), 3); // declared empty rounds retained
    assert_eq!(pairings.rounds[0].rows.len(), 1); // identical duplicate counted once
    assert!(pairings.rounds[1].rows.is_empty());
    assert!(pairings.rounds[2].rows.is_empty());
    let rows = out.tables.standings.rows;
    assert!(rows.iter().all(|r| r.rank.is_none() && !r.rank_shared));
    assert_eq!(
        rows.iter()
            .find(|r| r.name == "A")
            .unwrap()
            .game_points
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        rows.iter()
            .find(|r| r.name == "B")
            .unwrap()
            .game_points
            .as_deref(),
        Some("0")
    );
    assert!(
        out.tables
            .warnings
            .iter()
            .any(|w| w.code == "duplicate_game")
    );
    assert!(
        out.tables
            .warnings
            .iter()
            .any(|w| w.code == "quarantined_observations")
    );
}
#[test]
fn partial_team_keeps_alternating_color_and_withholds_final_match_points() {
    let a = player("A", Some("Home"));
    let b = player("B", Some("Away"));
    let c = player("C", Some("Home"));
    let d = player("D", Some("Away"));
    let mut first = game("1", "r1", a.clone(), b.clone(), "1-0");
    first.board = Some(1);
    first.table = Some(1);
    let mut second = game("2", "r1", d.clone(), c.clone(), "0-1");
    second.board = Some(2);
    second.table = Some(1);
    let mut invalid = game("3", "r1", a.clone(), c.clone(), "1-0");
    invalid.board = Some(3);
    invalid.table = Some(2);
    let mut rr = round("r1", "one");
    rr.finished = Some(true);
    let room = ChessComRoom {
        event_type: Some("team-swiss".into()),
        complete: Some(true),
        expected_boards: Some(2),
        players: vec![a, b, c, d],
        rounds: vec![rr],
        games: vec![first, invalid, second],
        ..Default::default()
    };
    let strict = derive_chesscom_room_core(&room, &RoomLimits::default()).unwrap_err();
    assert_eq!(strict.detail.as_deref(), Some("same_team_game"));
    let out = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(out.observed, room);
    assert_eq!(
        out.quarantined,
        [QuarantinedRoomGame {
            occurrence_index: 1,
            reason: RoomConflict::SameTeamGame
        }]
    );
    let RoomPairings::Team(p) = out.tables.pairings else {
        panic!("team")
    };
    let m = &p.rounds[0].rows[0];
    assert_eq!(m.white_pts.as_deref(), Some("2"));
    assert_eq!(m.black_pts.as_deref(), Some("0"));
    assert!(m.white_mp.is_none() && m.black_mp.is_none());
    assert_eq!(m.boards[1].home_name, "C");
    assert_eq!(m.boards[1].home_color, plyresults::BoardColor::Black);
    assert_eq!(m.boards[1].white_name.as_deref(), Some("D"));
    assert!(
        out.tables
            .standings
            .rows
            .iter()
            .all(|r| r.rank.is_none() && r.match_points.is_none())
    );
}
#[test]
fn unchanged_valid_strict_and_hard_resource_limits() {
    let a = player("A", None);
    let b = player("B", None);
    let room = ChessComRoom {
        event_type: Some("swiss".into()),
        players: vec![a.clone(), b.clone()],
        games: vec![game("g", "r", a, b, "½-½")],
        ..Default::default()
    };
    let strict = derive_chesscom_room_core(&room, &RoomLimits::default()).unwrap();
    let partial = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(partial.observed, room);
    assert!(partial.quarantined.is_empty());
    assert_eq!(partial.tables, strict);
    let limits = RoomLimits {
        max_games: 0,
        ..Default::default()
    };
    assert!(derive_partial_chesscom_room(room, &limits).is_err());
}

#[test]
fn ambiguity_blocks_only_candidate_rounds_and_preserves_independent_score() {
    let a = player("A", Some("Home"));
    let b = player("B", Some("Away"));
    let mut bad = game("bad", "ambiguous", a.clone(), b.clone(), "1-0");
    bad.table = Some(1);
    bad.board = Some(1);
    let mut valid = game("valid", "r3", a.clone(), b.clone(), "1-0");
    valid.table = Some(1);
    valid.board = Some(1);
    let mut rounds = vec![
        round("r1", "ambiguous"),
        round("r2", "ambiguous"),
        round("r3", "unique"),
    ];
    for r in &mut rounds {
        r.finished = Some(true);
    }
    let room = ChessComRoom {
        event_type: Some("team".into()),
        players: vec![a, b],
        games: vec![bad, valid],
        rounds,
        expected_boards: Some(1),
        complete: Some(true),
        ..Default::default()
    };
    let result = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(result.observed, room);
    assert_eq!(
        result.quarantined,
        [QuarantinedRoomGame {
            occurrence_index: 0,
            reason: RoomConflict::AmbiguousRoundReference
        }]
    );
    let RoomPairings::Team(pairings) = result.tables.pairings else {
        panic!("team")
    };
    assert!(pairings.rounds[0].rows.is_empty() && pairings.rounds[1].rows.is_empty());
    let independent = &pairings.rounds[2].rows[0];
    assert_eq!(independent.white_pts.as_deref(), Some("1"));
    assert_eq!(independent.white_mp.as_deref(), Some("2"));
    assert_eq!(independent.black_mp.as_deref(), Some("0"));
    assert!(
        result
            .tables
            .standings
            .rows
            .iter()
            .all(|r| r.rank.is_none())
    );
}
#[test]
fn partial_team_affiliation_is_occurrence_local_and_order_independent() {
    let a = player("A", None);
    let b = player("B", None);
    let c = player("C", None);
    let mut bad = game("bad", "r1", player("A", Some("Home")), b.clone(), "1-0");
    bad.white_team = Some("Other".into());
    bad.black_team = Some("Away".into());
    let mut good = game("good", "r2", a.clone(), c.clone(), "0-1");
    good.white_team = Some("Home".into());
    good.black_team = Some("Away".into());
    let mut room = ChessComRoom {
        event_type: Some("team".into()),
        players: vec![a, b, c],
        rounds: vec![round("r1", "one"), round("r2", "two")],
        games: vec![bad, good],
        expected_boards: Some(1),
        ..Default::default()
    };
    let forward = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    room.games.reverse();
    let reverse = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(
        forward.quarantined,
        [QuarantinedRoomGame {
            occurrence_index: 0,
            reason: RoomConflict::ConflictingTeamAffiliation
        }]
    );
    assert_eq!(
        reverse.quarantined,
        [QuarantinedRoomGame {
            occurrence_index: 1,
            reason: RoomConflict::ConflictingTeamAffiliation
        }]
    );
    assert_eq!(forward.tables, reverse.tables);
    let RoomPairings::Team(pairings) = reverse.tables.pairings else {
        panic!("team")
    };
    let m = &pairings.rounds[1].rows[0];
    assert_eq!(m.white_pts.as_deref(), Some("0"));
    assert_eq!(m.black_pts.as_deref(), Some("1"));
    assert_eq!(m.black_mp.as_deref(), Some("2"));
}

#[test]
fn partial_game_identifier_conflict_does_not_become_first_wins() {
    let a = player("A", None);
    let b = player("B", None);
    let c = player("C", None);
    let mut conflicting = game("collision", "r", a.clone(), b.clone(), "1-0");
    let original = conflicting.clone();
    conflicting.result = Some("0-1".into());
    let valid = game("valid", "r", a.clone(), c.clone(), "½-½");
    let mut room = ChessComRoom {
        event_type: Some("swiss".into()),
        players: vec![a, b, c],
        games: vec![original, valid, conflicting],
        ..Default::default()
    };
    let first = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    room.games.rotate_left(1);
    let second = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(first.tables, second.tables);
    assert_eq!(first.accepted_occurrences, 1);
    assert_eq!(second.accepted_occurrences, 1);
    assert_eq!(second.quarantined.len(), 2);
    let rows = &second.tables.standings.rows;
    assert_eq!(
        rows.iter()
            .find(|r| r.name == "A")
            .unwrap()
            .game_points
            .as_deref(),
        Some("½")
    );
    assert_eq!(
        rows.iter()
            .find(|r| r.name == "C")
            .unwrap()
            .game_points
            .as_deref(),
        Some("½")
    );
}

#[test]
fn irreparable_identity_and_resource_errors_remain_hard() {
    let mut a = player("A", None);
    a.fide_id = Some("123".into());
    let mut conflicted = a.clone();
    conflicted.fide_id = Some("456".into());
    let room = ChessComRoom {
        players: vec![a, conflicted],
        ..Default::default()
    };
    let err = derive_partial_chesscom_room(room, &RoomLimits::default()).unwrap_err();
    assert_eq!(err.detail.as_deref(), Some("conflicting_player_identity"));
    let a = player("a", None);
    let b = player("b", None);
    let room = ChessComRoom {
        players: vec![a.clone(), b.clone()],
        games: vec![
            game("1", "r", a.clone(), b.clone(), "*"),
            game("2", "r", a, b, "*"),
        ],
        ..Default::default()
    };
    let err = derive_partial_chesscom_room(
        room,
        &RoomLimits {
            max_games: 1,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.code, ErrorCode::ResourceLimit);
}

#[test]
fn partial_wire_rejects_unsafe_js_integer() {
    let mut a = player("a", None);
    a.rating = Some(9_007_199_254_740_992);
    let room = ChessComRoom {
        players: vec![a],
        ..Default::default()
    };
    assert_eq!(
        derive_partial_chesscom_room(room, &RoomLimits::default())
            .unwrap_err()
            .detail
            .as_deref(),
        Some("snapshot_numeric_range")
    );
}

#[test]
fn round_local_identity_requires_explicit_scope_and_unique_declared_links() {
    let a = player("a", None);
    let b = player("b", None);
    let first = game("shared", "r1", a.clone(), b.clone(), "1-0");
    let second = game("shared", "r2", a.clone(), b.clone(), "0-1");
    let mut room = ChessComRoom {
        players: vec![a.clone(), b.clone()],
        rounds: vec![round("r1", "one"), round("r2", "two")],
        games: vec![first.clone(), second],
        ..Default::default()
    };
    let global = derive_partial_chesscom_room(room.clone(), &RoomLimits::default()).unwrap();
    assert_eq!(global.quarantined.len(), 2);
    let scoped = derive_partial_chesscom_room_with_scope(
        room.clone(),
        &RoomLimits::default(),
        RoomGameIdentityScope::ResolvedRound,
    )
    .unwrap();
    assert_eq!(scoped.observed, room);
    assert_eq!(scoped.accepted_occurrences, 2);
    assert!(scoped.coalesced_occurrences.is_empty() && scoped.quarantined.is_empty());
    assert_eq!(
        scoped
            .tables
            .standings
            .rows
            .iter()
            .find(|r| r.name == "a")
            .unwrap()
            .game_points
            .as_deref(),
        Some("1")
    );
    // An identical repetition inside the same resolved round still coalesces.
    room.games.push(first);
    let scoped = derive_partial_chesscom_room_with_scope(
        room.clone(),
        &RoomLimits::default(),
        RoomGameIdentityScope::ResolvedRound,
    )
    .unwrap();
    assert_eq!(scoped.accepted_occurrences, 3);
    assert_eq!(scoped.coalesced_occurrences, vec![2]);
    // A missing/unresolved round cannot be safely disambiguated from either.
    room.games.push(game("shared", "no-match", a, b, "½-½"));
    let scoped = derive_partial_chesscom_room_with_scope(
        room.clone(),
        &RoomLimits::default(),
        RoomGameIdentityScope::ResolvedRound,
    )
    .unwrap();
    assert_eq!(scoped.observed, room);
    assert_eq!(scoped.quarantined.len(), 4);
    assert_eq!(scoped.accepted_occurrences, 0);
}

#[cfg(feature = "room-json")]
#[test]
fn partial_events_id_only_and_conflict_clears_tiebreaks_override() {
    let raw = br#"{
      "room": {"id": 50, "name": "Partial Events", "eventType": "swiss", "scoring": "1-1/2", "tiebreaksOverride": "2\n1"},
      "rounds": [{"id": 1, "roomId": 50, "slug": "01"}],
      "games": [
        {"id": 100, "roomId": 50, "roundId": 1, "whiteId": 1, "blackId": 2, "white": {"id": 1, "name": "One"}, "black": {"id": 2, "name": "Two"}, "result": "1-0"},
        {"id": 100, "roomId": 50, "roundId": 1, "whiteId": 1, "blackId": 2, "white": {"id": 1, "name": "One"}, "black": {"id": 2, "name": "Two"}, "result": "0-1"},
        {"id": 101, "roomId": 50, "roundId": 1, "whiteId": 3, "blackId": 4, "white": {"id": 3, "name": "Three"}, "black": {"id": 4, "name": "Four"}, "result": "1-0"}
      ]
    }"#;
    let out = derive_partial_chesscom_room_json(raw, &RoomLimits::default()).unwrap();
    assert_eq!(out.accepted_occurrences, 1);
    assert_eq!(out.quarantined.len(), 2);
    assert_eq!(out.observed.tiebreaks_override.as_deref(), Some("2\n1"));
    assert!(
        !out.tables
            .warnings
            .iter()
            .any(|w| w.code == "tiebreaks_override_applied")
    );
    assert!(
        !out.tables
            .derivation
            .ranking_basis
            .contains("tiebreaksOverride")
    );
    assert!(
        out.tables
            .standings
            .rows
            .iter()
            .all(|r| r.rank.is_none() && r.match_points.is_none())
    );
    assert_eq!(
        out.tables
            .standings
            .rows
            .iter()
            .find(|r| r.name == "Three")
            .unwrap()
            .game_points
            .as_deref(),
        Some("1")
    );
}
