#![cfg(feature = "room-json")]
use plyresults::{BoardColor, room::*, tournament::*};
use serde_json::{Value, json};
fn run(games: Value, typ: Option<&str>, format: Option<&str>) -> Value {
    json!({"room":{"id":1,"name":"Synthetic","eventType":typ,"format":format},
           "rounds":[{"id":1,"slug":"1"}],"games":games})
}
fn core(v: &Value) -> DerivedRoomTables {
    derive_chesscom_room_json(&serde_json::to_vec(v).unwrap(), &RoomLimits::default()).unwrap()
}
fn canon(v: &Value) -> ExperimentalRoomSnapshot {
    parse_experimental_chesscom_room(
        &serde_json::to_vec(v).unwrap(),
        &ExperimentalRoomContext {
            include_observations: true,
            ..Default::default()
        },
        &RoomLimits::default(),
    )
    .unwrap()
}
#[test]
fn scored_byes_and_ambiguous_byes() {
    for (result, white, black, expected) in [
        (
            "1/2-0",
            json!({"id":1,"name":"P"}),
            json!({"name":"bye"}),
            "½",
        ),
        (
            "0-1/2",
            json!({"name":"bye"}),
            json!({"id":1,"name":"P"}),
            "½",
        ),
        ("1-0", json!({"id":1,"name":"P"}), json!(null), "1"),
        (
            "0-0",
            json!({"id":1,"name":"P"}),
            json!({"name":"bye"}),
            "0",
        ),
        ("", json!({"id":1,"name":"P"}), json!(null), "0"),
    ] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":white,"black":black,"status":"bye","result":result}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert_eq!(t.standings.rows.len(), 1);
        assert_eq!(t.standings.rows[0].game_points.as_deref(), Some(expected));
        assert_eq!(
            t.standings.rows[0].values,
            vec![Some("0".into()), Some("0".into())]
        );
    }
    let v = run(
        json!([{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},"status":"bye","result":"1-0"}]),
        Some("swiss"),
        None,
    );
    let t = core(&v);
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.game_points.as_deref() == Some("0"))
    );
    assert!(t.warnings.iter().any(|w| w.code == "ambiguous_bye_score"));
}
#[test]
fn unfinished_state_precedes_result_and_forfeit() {
    for status in [
        "live",
        "ongoing",
        "cancelled",
        "postponed",
        "withdrawn",
        "unplayed",
        "scheduled",
    ] {
        for result in ["1-0", "1-0f", "0-0"] {
            let v = run(
                json!([{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},"status":status,"termination":"forfeit","result":result}]),
                Some("swiss"),
                None,
            );
            let t = core(&v);
            assert!(
                t.standings
                    .rows
                    .iter()
                    .all(|r| r.game_points.as_deref() == Some("0"))
            );
            assert!(
                t.warnings
                    .iter()
                    .any(|w| w.code == "conflicting_result_status")
            );
            let c = canon(&v);
            let observed = &c.observed_games.as_ref().unwrap()[0].game;
            assert_ne!(observed.status, GameStatus::Played);
            assert_ne!(observed.status, GameStatus::Forfeit);
            let p = c
                .views
                .iter()
                .find_map(|v| {
                    if let TournamentView::Pairings { rounds, .. } = &v.view {
                        Some(rounds)
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(p[0].games[0].status, observed.status);
        }
    }
}
#[test]
fn format_scope_and_numeric_identity() {
    let g = json!([{"id":1,"roundId":1,"white":{"id":111,"fideId":901,"name":"Same"},"black":{"id":222,"fideId":902,"name":"Same"},"result":"1-0"}]);
    for (ty, fmt) in [
        (None, None),
        (Some("individual"), None),
        (Some("arena"), None),
        (Some("swiss"), Some("knockout")),
        (Some("match"), None),
    ] {
        let v = run(g.clone(), ty, fmt);
        let c = canon(&v);
        assert!(
            !c.views
                .iter()
                .any(|v| matches!(v.view, TournamentView::Standings { .. }))
        );
        assert!(core(&v).standings.rows.iter().all(|r| r.rank.is_none()));
    }
    let c = canon(&run(g, Some("swiss"), None));
    let mut ids = vec![];
    for v in c.views {
        let mut participants = vec![];
        match v.view {
            TournamentView::Standings { rows, .. } => {
                participants.extend(rows.into_iter().map(|r| r.participant))
            }
            TournamentView::StartingList { rows, .. } => {
                participants.extend(rows.into_iter().map(|r| r.participant))
            }
            TournamentView::Pairings { rounds, .. } => {
                for r in rounds {
                    for g in r.games {
                        for s in [g.first, g.second] {
                            if let Fact::Value(p) = s.participant {
                                participants.push(p)
                            }
                        }
                    }
                }
            }
            _ => continue,
        }
        let mut pair = vec![];
        for p in participants {
            assert_eq!(
                p.id_namespace,
                Fact::Value(IdentityNamespace::ChessComPlayerId)
            );
            if let (Fact::Value(id), Fact::Value(fide)) = (p.provider_id, p.fide_id) {
                pair.push((id, fide));
            } else {
                panic!("identity lost")
            }
        }
        pair.sort();
        ids.push(pair);
    }
    assert_eq!(ids.len(), 3);
    assert!(
        ids.iter()
            .all(|x| x == &vec![("111".into(), "901".into()), ("222".into(), "902".into())])
    );
}
#[test]
fn conflicting_component_quarantines_only_affected_occurrences() {
    let bad = json!([{"id":1,"roundId":1,"white":{"id":1,"fideId":101},"black":{"id":2},"result":"1-0"},
                   {"id":2,"roundId":1,"white":{"id":3,"fideId":101},"black":{"id":4},"result":"1-0"},
                   {"id":3,"roundId":1,"white":{"id":5},"black":{"id":6},"result":"1-0"}]);
    for reverse in [false, true] {
        let mut games = bad.clone();
        if reverse {
            games.as_array_mut().unwrap().reverse();
        }
        let v = run(games, Some("swiss"), None);
        let bytes = serde_json::to_vec(&v).unwrap();
        assert!(derive_chesscom_room_json(&bytes, &RoomLimits::default()).is_err());
        let p = derive_partial_chesscom_room_json(&bytes, &RoomLimits::default()).unwrap();
        assert_eq!(p.accepted_occurrences, 1);
        assert_eq!(p.quarantined.len(), 2);
        assert!(
            p.quarantined
                .iter()
                .all(|r| r.reason == RoomConflict::ConflictingPlayerIdentity)
        );
        assert!(p.tables.standings.rows.iter().all(|r| r.rank.is_none()));
    }
}
#[test]
fn team_board_color_does_not_flip_chess_result() {
    let v = json!({"name":"Synthetic","eventType":"team-swiss","expectedBoards":2,"scoring":"w(1 1/2 0), t(2 1 0)","games":[
        {"id":1,"roundId":1,"table":1,"board":1,"white":{"id":1},"black":{"id":2},"whiteTeam":"A","blackTeam":"B","result":"1-0"},
        {"id":2,"roundId":1,"table":1,"board":2,"white":{"id":3},"black":{"id":4},"whiteTeam":"B","blackTeam":"A","result":"1-0"}]});
    let c = canon(&v);
    let p = c
        .views
        .iter()
        .find_map(|v| {
            if let TournamentView::Pairings { rounds, .. } = &v.view {
                Some(rounds)
            } else {
                None
            }
        })
        .unwrap();
    let boards = &p[0].matches[0].games;
    assert_eq!(boards.len(), 2);
    assert_eq!(boards[1].first.color, Fact::Value(BoardColor::Black));
    assert_eq!(boards[1].outcome, Fact::Value(GameOutcome::WhiteWin));
    let Fact::Value(p) = &boards[1].first.participant else {
        panic!("missing home side")
    };
    assert_eq!(p.provider_id, Fact::Value("4".into()));
}

#[test]
fn unsupported_scoring_does_not_generate_tournament_ranks() {
    let v = json!({"name":"Synthetic","eventType":"swiss","scoring":"3-1-0","rounds":[{"id":1}],"games":[{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},"result":"1-0"}]});
    assert!(core(&v).standings.rows.iter().all(|r| r.rank.is_none()));
    assert!(
        !canon(&v)
            .views
            .iter()
            .any(|v| matches!(v.view, TournamentView::Standings { .. }))
    );
    let team = json!({"name":"Synthetic","eventType":"team-swiss","expectedBoards":1,"scoring":"w(3 1 0), t(2 1 0)","rounds":[{"id":1}],"games":[{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},"whiteTeam":"A","blackTeam":"B","result":"1-0"}]});
    assert!(
        core(&team)
            .standings
            .rows
            .iter()
            .all(|r| r.rank.is_none() && r.match_points.is_none())
    );
}

#[test]
fn transitive_identity_conflict_is_rejected_even_without_roster() {
    // Each direct edge is individually functional, but the connected graph
    // joins two different usernames through the same FIDE/provider identity.
    let v = run(
        json!([
            {"id":1,"roundId":1,"white":{"username":"a","fideId":"100"},"black":{"id":10},"result":"1-0"},
            {"id":2,"roundId":1,"white":{"fideId":"100","id":1},"black":{"id":11},"result":"1-0"},
            {"id":3,"roundId":1,"white":{"id":1,"username":"b"},"black":{"id":12},"result":"1-0"},
            {"id":4,"roundId":1,"white":{"id":13},"black":{"id":14},"result":"0-1"}
        ]),
        Some("swiss"),
        None,
    );
    for reverse in [false, true] {
        let mut r = v.clone();
        if reverse {
            r["games"].as_array_mut().unwrap().reverse();
        }
        let bytes = serde_json::to_vec(&r).unwrap();
        assert!(derive_chesscom_room_json(&bytes, &RoomLimits::default()).is_err());
        let p = derive_partial_chesscom_room_json(&bytes, &RoomLimits::default()).unwrap();
        assert_eq!(p.accepted_occurrences, 1);
        assert_eq!(p.quarantined.len(), 3);
        assert!(
            p.quarantined
                .iter()
                .all(|q| q.reason == RoomConflict::ConflictingPlayerIdentity)
        );
    }
}

#[test]
fn scored_unplayed_termination_is_a_nonplayed_award() {
    for (result, status, expected_status, point_sum) in [
        ("0-1", None, GameStatus::Forfeit, 1_u32),
        ("1-0", None, GameStatus::Forfeit, 1),
        ("0-0", None, GameStatus::Forfeit, 0),
        ("", None, GameStatus::Unplayed, 0),
        ("*", None, GameStatus::Unplayed, 0),
        ("1/2-1/2", None, GameStatus::Awarded, 1),
        ("0-1", Some("live"), GameStatus::Live, 0),
    ] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A","title":" "},"black":{"id":2,"name":"B","title":""},"blackTitle":" FM ","termination":"Unplayed","status":status,"result":result}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert_eq!(
            t.standings
                .rows
                .iter()
                .map(|r| r
                    .game_points
                    .as_deref()
                    .unwrap_or("0")
                    .replace("½", ".5")
                    .parse::<f64>()
                    .unwrap())
                .sum::<f64>(),
            f64::from(point_sum)
        );
        assert!(
            t.standings
                .rows
                .iter()
                .all(|r| r.values.get(1).and_then(Option::as_deref) == Some("0"))
        );
        assert_eq!(
            t.standings
                .rows
                .iter()
                .find(|r| r.name == "A")
                .unwrap()
                .title,
            None
        );
        assert_eq!(
            t.standings
                .rows
                .iter()
                .find(|r| r.name == "B")
                .unwrap()
                .title
                .as_deref(),
            Some("FM")
        );
        let c = canon(&v);
        let game = &c.observed_games.as_ref().unwrap()[0].game;
        assert_eq!(game.status, expected_status);
        assert_ne!(game.outcome, Fact::Value(GameOutcome::BlackWin));
        assert_ne!(game.outcome, Fact::Value(GameOutcome::WhiteWin));
        let projected = c
            .views
            .iter()
            .find_map(|v| match &v.view {
                TournamentView::Pairings { rounds, .. } => Some(&rounds[0].games[0]),
                _ => None,
            })
            .unwrap();
        assert_eq!(projected.status, expected_status);
    }
}

#[test]
fn forfeit_draw_aborted_double_forfeit_and_blank_observed_titles() {
    // 1. termination="forfeit" / status="forfeit" with draw preserves ½-½ as Awarded (0 played wins, no unknown_forfeit_score)
    for (st, term, res) in [
        (None, Some("forfeit"), "1/2-1/2"),
        (None, Some("forfeit"), "0.5-0.5"),
        (Some("forfeit"), None, "1/2-1/2"),
    ] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"status":st,"termination":term,"result":res}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert!(
            !t.warnings.iter().any(|w| w.code == "unknown_forfeit_score"),
            "unexpected unknown_forfeit_score for {st:?} {term:?} {res}"
        );
        assert_eq!(t.standings.rows[0].game_points.as_deref(), Some("½"));
        assert_eq!(t.standings.rows[1].game_points.as_deref(), Some("½"));
        assert!(
            t.standings
                .rows
                .iter()
                .all(|r| r.values[1].as_deref() == Some("0"))
        );
        let c = canon(&v);
        assert_eq!(
            c.observed_games.as_ref().unwrap()[0].game.status,
            GameStatus::Awarded
        );
        assert_eq!(
            c.observed_games.as_ref().unwrap()[0].game.outcome,
            Fact::NotApplicable
        );
        let projected = c
            .views
            .iter()
            .find_map(|vw| match &vw.view {
                TournamentView::Pairings { rounds, .. } => Some(&rounds[0].games[0]),
                _ => None,
            })
            .unwrap();
        assert_eq!(projected.status, GameStatus::Awarded);
        assert_eq!(projected.outcome, Fact::NotApplicable);
    }

    // 2. termination="aborted" with 0-0 / "" / "*" => Unplayed (legacy) / Cancelled (canonical), never Forfeit, no warning
    for res in ["0-0", "", "*"] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"termination":"aborted","result":res}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert!(
            !t.warnings
                .iter()
                .any(|w| w.code == "conflicting_result_status")
        );
        assert!(
            t.standings
                .rows
                .iter()
                .all(|r| r.game_points.as_deref() == Some("0"))
        );
        let RoomPairings::Individual(p) = t.pairings else {
            panic!()
        };
        assert_eq!(
            p.rounds[0].rows[0].status,
            plyresults::PairingStatus::Unplayed
        );
        let c = canon(&v);
        assert_eq!(
            c.observed_games.as_ref().unwrap()[0].game.status,
            GameStatus::Cancelled
        );
        let projected = c
            .views
            .iter()
            .find_map(|vw| match &vw.view {
                TournamentView::Pairings { rounds, .. } => Some(&rounds[0].games[0]),
                _ => None,
            })
            .unwrap();
        assert_eq!(projected.status, GameStatus::Cancelled);
    }
    // Aborted with decisive score withholds score and warns conflicting_result_status
    let bad_abort = run(
        json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"termination":"aborted","result":"1-0"}]),
        Some("swiss"),
        None,
    );
    let t = core(&bad_abort);
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "conflicting_result_status")
    );
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.game_points.as_deref() == Some("0"))
    );

    // 3. Explicit double-forfeit / double_forfeit
    for (term, res) in [
        ("double-forfeit", "0-0"),
        ("double_forfeit", "0f-0f"),
        ("double-forfeit", ""),
        ("double-forfeit", "*"),
    ] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"termination":term,"result":res}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert!(!t.warnings.iter().any(|w| w.code == "unknown_forfeit_score"));
        assert!(
            t.standings
                .rows
                .iter()
                .all(|r| r.game_points.as_deref() == Some("0"))
        );
        let RoomPairings::Individual(p) = t.pairings else {
            panic!()
        };
        assert_eq!(
            p.rounds[0].rows[0].status,
            plyresults::PairingStatus::Forfeit
        );
    }
    let bad_df = run(
        json!([{"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"termination":"double-forfeit","result":"1-0"}]),
        Some("swiss"),
        None,
    );
    let t = core(&bad_df);
    assert!(t.warnings.iter().any(|w| w.code == "unknown_forfeit_score"));
    assert!(
        t.standings
            .rows
            .iter()
            .all(|r| r.game_points.as_deref() == Some("0"))
    );

    // 4. Online terminations and blank game-level whiteTitle/blackTitle normalization in observed_games
    let v = run(
        json!([
            {"id":1,"roundId":1,"white":{"id":1,"name":"A"},"black":{"id":2,"name":"B"},"whiteTitle":"","blackTitle":"  ","termination":"abandoned","result":"1-0"},
            {"id":2,"roundId":1,"white":{"id":3,"name":"C"},"black":{"id":4,"name":"D"},"termination":"timevsinsufficient","result":"1/2-1/2"},
            {"id":3,"roundId":1,"white":{"id":5,"name":"E"},"black":{"id":6,"name":"F"},"termination":"PlayerFive won by resignation","result":"1-0"}
        ]),
        Some("swiss"),
        None,
    );
    let c = canon(&v);
    let obs = c.observed_games.as_ref().unwrap();
    assert_eq!(obs[0].game.status, GameStatus::Played);
    assert_eq!(obs[1].game.status, GameStatus::Played);
    assert_eq!(obs[2].game.status, GameStatus::Played);
    if let Fact::Value(p) = &obs[0].game.first.participant {
        assert_eq!(p.title, Fact::Missing);
    } else {
        panic!("expected white participant");
    }
    if let Fact::Value(p) = &obs[0].game.second.participant {
        assert_eq!(p.title, Fact::Missing);
    } else {
        panic!("expected black participant");
    }
}

#[test]
fn conservative_lifecycle_and_identity_only_byes() {
    let v: Value = serde_json::from_slice(include_bytes!(
        "../fixtures/room/events-lifecycle-identity-guards.json"
    ))
    .unwrap();
    let c = canon(&v);
    let observed = c.observed_games.as_ref().unwrap();
    let expected = [
        GameStatus::Cancelled,
        GameStatus::Cancelled,
        GameStatus::Unplayed,
        GameStatus::Unknown,
        GameStatus::Bye,
        GameStatus::Bye,
        GameStatus::Bye,
        GameStatus::Played,
        GameStatus::Awarded,
        GameStatus::Forfeit,
        GameStatus::Unknown,
        GameStatus::Cancelled,
        GameStatus::Bye,
        GameStatus::Bye,
        GameStatus::Cancelled,
        GameStatus::Forfeit,
        GameStatus::Forfeit,
    ];
    assert_eq!(
        observed.iter().map(|o| o.game.status).collect::<Vec<_>>(),
        expected
    );
    let projected = c
        .views
        .iter()
        .find_map(|view| match &view.view {
            TournamentView::Pairings { rounds, .. } => Some(&rounds[0].games),
            _ => None,
        })
        .unwrap();
    // Pairings are ordered by pairing identity, not raw source ordinal.
    let project = |index: usize| {
        let id = (index + 1).to_string();
        projected
            .iter()
            .find(|g| g.provider_id == Fact::Value(id.clone()))
            .unwrap()
    };
    for (i, status) in expected.iter().enumerate() {
        assert_eq!(project(i).status, *status);
    }
    for (i, first_side, provider_id, fide_id) in [
        (4, false, Some("8"), None),
        (5, false, Some("9"), None),
        (6, true, Some("10"), None),
        (12, false, None, Some("990013")),
        (13, false, Some("synthetic-u14"), None),
    ] {
        for game in [&observed[i].game, project(i)] {
            let (side, absent) = if first_side {
                (&game.first, &game.second)
            } else {
                (&game.second, &game.first)
            };
            assert_eq!(absent.participant, Fact::NotApplicable);
            let Fact::Value(participant) = &side.participant else {
                panic!("stable bye participant lost: {i}")
            };
            if let Some(id) = provider_id {
                assert_eq!(participant.provider_id, Fact::Value(id.to_owned()));
            }
            if let Some(id) = fide_id {
                assert_eq!(participant.fide_id, Fact::Value(id.to_owned()));
            }
            assert_eq!(game.outcome, Fact::NotApplicable);
        }
    }
    let t = core(&v);
    assert_eq!(
        t.standings
            .rows
            .iter()
            .filter(|row| row.game_points.as_deref() == Some("1"))
            .count(),
        6
    );
    assert_eq!(
        t.standings
            .rows
            .iter()
            .filter(|row| row.game_points.as_deref() == Some("½"))
            .count(),
        2
    );
    assert!(t.warnings.iter().any(|w| w.code == "unknown_game_status"));
    assert!(
        t.warnings
            .iter()
            .any(|w| w.code == "conflicting_result_status")
    );
    assert!(t.warnings.iter().any(|w| w.code == "unknown_forfeit_score"));
}

#[test]
fn terminal_lifecycle_aliases_preserve_ordinary_results() {
    for status in [
        "played",
        "finished",
        "complete",
        "completed",
        "ended",
        "final",
    ] {
        let v = run(
            json!([{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},
            "status":status,"result":"1-0"}]),
            Some("swiss"),
            None,
        );
        let t = core(&v);
        assert!(
            t.standings
                .rows
                .iter()
                .any(|r| r.game_points.as_deref() == Some("1")),
            "{status}"
        );
        assert!(
            !t.warnings.iter().any(|w| w.code == "unknown_game_status"),
            "{status}"
        );
        assert_eq!(
            canon(&v).observed_games.unwrap()[0].game.status,
            GameStatus::Played
        );
    }
    let v = run(
        json!([{"id":1,"roundId":1,"white":{"id":1},"black":{"id":2},
        "status":"aborted","result":"0-0"}]),
        Some("swiss"),
        None,
    );
    assert!(
        !core(&v)
            .warnings
            .iter()
            .any(|w| w.code == "conflicting_result_status")
    );
    assert_eq!(
        canon(&v).observed_games.unwrap()[0].game.status,
        GameStatus::Cancelled
    );
}
