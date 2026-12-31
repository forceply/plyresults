#![cfg(feature = "room-json")]
use plyresults::{EventKind, PairingStatus, room::*};
use serde_json::{Value, json};
#[test]
fn all_room_fixture_contracts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/room");
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["schema_version"], 1);
    let entries = manifest["fixtures"].as_array().unwrap();
    assert_eq!(entries.len(), 16);
    for e in entries {
        let name = e["name"].as_str().unwrap();
        let bytes = std::fs::read(root.join(name)).unwrap();
        assert_eq!(json!(bytes.len()), e["bytes"], "{name}");
        let result = derive_chesscom_room_json(&bytes, &RoomLimits::default());
        assert_eq!(result.is_ok(), e["expect_ok"].as_bool().unwrap(), "{name}");
        match result {
            Err(err) => assert_eq!(json!(err.detail), e["expected_error_detail"], "{name}"),
            Ok(t) => {
                assert!(!t.derivation.authoritative, "{name}");
                assert_eq!(json!(t.standings.kind), e["expected_kind"], "{name}");
                assert_eq!(json!(t.standings.rows.len()), e["expected_rows"], "{name}");
                assert_eq!(t.starting_list.rows.len(), t.standings.rows.len(), "{name}");
                assert_eq!(
                    json!(t.schedule.entries.len()),
                    e["expected_rounds"],
                    "{name}"
                );
                let (games, matches, statuses): (_, _, Vec<PairingStatus>) = match &t.pairings {
                    RoomPairings::Individual(p) => {
                        let v: Vec<_> = p
                            .rounds
                            .iter()
                            .flat_map(|r| r.rows.iter().map(|g| g.status))
                            .collect();
                        (v.len(), 0, v)
                    }
                    RoomPairings::Team(p) => (
                        0,
                        p.rounds.iter().map(|r| r.rows.len()).sum(),
                        p.rounds
                            .iter()
                            .flat_map(|r| {
                                r.rows
                                    .iter()
                                    .flat_map(|m| m.boards.iter().map(|b| b.status))
                            })
                            .collect(),
                    ),
                };
                assert_eq!(json!(games), e["expected_games"], "{name}");
                assert_eq!(json!(matches), e["expected_matches"], "{name}");
                for (key, status) in [
                    ("expected_byes", PairingStatus::Bye),
                    ("expected_forfeits", PairingStatus::Forfeit),
                    ("expected_unplayed", PairingStatus::Unplayed),
                    ("expected_awarded", PairingStatus::Awarded),
                ] {
                    assert_eq!(
                        json!(statuses.iter().filter(|s| **s == status).count()),
                        e[key],
                        "{name} {key}"
                    );
                }
                assert_eq!(
                    json!(t.standings.rows.iter().any(|r| r.match_points.is_some())),
                    e["expected_has_match_points"],
                    "{name}"
                );
                assert_eq!(
                    json!(t.standings.rows.iter().all(|r| r.rank.is_none())),
                    e["expected_ranks_withheld"],
                    "{name}"
                );
                assert_eq!(
                    json!(t.derivation.scoring_basis),
                    e["expected_scoring_basis"],
                    "{name}"
                );
                for w in e["expected_warnings_include"].as_array().unwrap() {
                    assert!(
                        t.warnings.iter().any(|x| json!(x.code) == *w),
                        "{name} missing {w}"
                    );
                }
                for w in e["expected_warnings_exclude"].as_array().unwrap() {
                    assert!(
                        !t.warnings.iter().any(|x| json!(x.code) == *w),
                        "{name} unexpected {w}"
                    );
                }
                let expected = e["expected_top"].as_array().unwrap();
                let actual: Vec<_> = t
                    .standings
                    .rows
                    .iter()
                    .take(expected.len())
                    .map(|r| json!([r.rank, r.name, r.game_points, r.match_points]))
                    .collect();
                assert_eq!(&actual, expected, "{name}");
                if t.standings.kind == EventKind::Player {
                    assert!(
                        !t.standings.rows.iter().any(|r| r.match_points.is_some()),
                        "{name}"
                    );
                }
            }
        }
        if let Some(n) = e["expected_partial_quarantined"].as_u64() {
            let p = derive_partial_chesscom_room_json(&bytes, &RoomLimits::default())
                .unwrap_or_else(|err| panic!("{name}: {err:?}"));
            assert_eq!(p.quarantined.len() as u64, n, "{name}");
            assert_eq!(
                p.accepted_occurrences + p.quarantined.len(),
                p.observed.games.len(),
                "{name}"
            );
        }
    }
}
