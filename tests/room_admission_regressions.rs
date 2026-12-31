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
