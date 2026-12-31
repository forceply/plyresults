use plyresults::{
    TimeControl, TimeControlStage, normalize_time_control,
    tournament::{Fact, TournamentProvider::*},
};

fn clock(raw: &str, provider: plyresults::tournament::TournamentProvider) -> TimeControl {
    match normalize_time_control(Some(raw), provider) {
        Fact::Value(tc) => tc,
        other => panic!("expected clock for {raw:?}, got {other:?}"),
    }
}
fn stage(
    initial_seconds: u32,
    increment_seconds: Option<u32>,
    moves: Option<u32>,
) -> TimeControlStage {
    TimeControlStage {
        initial_seconds,
        increment_seconds,
        moves,
    }
}
#[test]
fn pgntime_control_is_checked_and_exact() {
    assert_eq!(
        clock("180", ChessCom),
        TimeControl {
            stages: vec![stage(180, Some(0), None)],
            compact: "3+0".into()
        }
    );
    assert_eq!(
        clock("180+2", ChessCom).stages,
        vec![stage(180, Some(2), None)]
    );
    assert_eq!(clock("95+0", ChessCom).compact, "1m 35s+0s");
    assert_eq!(clock("180+2", ChessCom).compact, "3+2");
    assert_eq!(clock("900+10", ChessCom).compact, "15+10");
    assert_eq!(clock("150+2", ChessCom).compact, "2m 30s+2s");
    assert_eq!(clock("90 min", ChessResults).compact, "90m");
    assert_eq!(clock("90 min + 0 sec", ChessResults).compact, "90+0");
    assert_eq!(
        clock("40/5400:1800+30", ChessCom),
        TimeControl {
            stages: vec![stage(5400, None, Some(40)), stage(1800, Some(30), None)],
            compact: "40 moves / 90m; 30+30".into(),
        }
    );
    for invalid in [
        "0",
        "0+2",
        "180+2+3",
        "+2",
        "180+",
        "-1",
        "?",
        "-",
        "180:300",
        "40/0:30",
        "5400:40+30;1800+30",
        "40/5400:garbage",
        "*180",
        "180 d2",
        "4294967296",
        "180+4294967296",
        "1/1:1/1:1/1:1/1:1/1:1/1:1/1:1/1:1",
    ] {
        assert_eq!(
            normalize_time_control(Some(invalid), ChessCom),
            Fact::Unknown,
            "{invalid}"
        );
    }
    assert_eq!(
        clock("4294967295", ChessCom).stages[0].initial_seconds,
        u32::MAX
    );
    assert_eq!(
        normalize_time_control(Some(&" ".repeat(257)), ChessCom),
        Fact::Unknown
    );
    assert_eq!(normalize_time_control(Some(" "), ChessCom), Fact::Missing);
    assert_eq!(normalize_time_control(None, ChessCom), Fact::Missing);
}
#[test]
fn xlsx_explicit_units_only_and_multilingual() {
    for raw in [
        "90 min + 30 sec",
        "90 Minuten + 30 Sekunden",
        "90 minutos + 30 segundos",
        "90 мин + 30 сек",
        "90 דקות + 30 שניות",
        "90 minutes + 30 secondes",
        "90min+30sec",
    ] {
        let c = clock(raw, ChessResults);
        assert_eq!(c.stages, vec![stage(5400, Some(30), None)], "{raw}");
        assert_eq!(c.compact, "90+30");
    }
    assert_eq!(
        clock("1 h", ChessResults).stages,
        vec![stage(3600, None, None)]
    );
    assert_eq!(
        clock("90 min + 0 sec", ChessResults).stages,
        vec![stage(5400, Some(0), None)]
    );
    for raw in [
        "180",
        "3+2",
        "90 min + 30",
        "90+30 sec",
        "50m delay",
        "1h 30min",
        "4294967295 min",
        "90 min + 30 sec/move",
        "90 мин + 2",
        "0 min",
    ] {
        assert_eq!(
            normalize_time_control(Some(raw), ChessResults),
            Fact::Unknown,
            "{raw}"
        );
    }
    for provider in [Lichess, FideTrf, SwissManager] {
        assert_eq!(normalize_time_control(Some("180"), provider), Fact::Unknown);
    }
}
#[cfg(feature = "room-json")]
#[test]
fn canonical_rooms_keep_raw_and_typed_metadata_and_conflicts_unknown() {
    use plyresults::{
        room::RoomLimits,
        tournament::{ExperimentalRoomContext, parse_experimental_chesscom_room},
    };
    let data = include_bytes!("../fixtures/room/events-swiss-bye-override.json");
    let result = parse_experimental_chesscom_room(
        data,
        &ExperimentalRoomContext::default(),
        &RoomLimits::default(),
    )
    .unwrap();
    assert!(!result.views.is_empty());
    for view in &result.views {
        assert_eq!(view.metadata.time_control.as_deref(), Some("180+2"));
        assert_eq!(view.time_control, Fact::Value(clock("180+2", ChessCom)));
    }
    let mut value: serde_json::Value = serde_json::from_slice(data).unwrap();
    value["room"]["timeControls"] = serde_json::json!("600");
    let result = parse_experimental_chesscom_room(
        &serde_json::to_vec(&value).unwrap(),
        &ExperimentalRoomContext::default(),
        &RoomLimits::default(),
    )
    .unwrap();
    assert!(
        result.views.iter().all(|v| v.time_control == Fact::Unknown
            && v.metadata.time_control.as_deref() == Some("180+2"))
    );
}

#[test]
fn canonical_xlsx_keeps_original_clock_label_and_unknown_distinct() {
    use plyresults::{ChessResultsContext, ParseLimits, TableKind, parse_tournament_xlsx};
    for (bytes, raw, expected) in [
        (
            include_bytes!("../fixtures/admitted/individual-standings-time-control-de.xlsx")
                .as_slice(),
            "90 Minuten + 30 Sekunden",
            Fact::Value(clock("90 Minuten + 30 Sekunden", ChessResults)),
        ),
        (
            include_bytes!("../fixtures/admitted/individual-standings-time-control-ambiguous.xlsx")
                .as_slice(),
            "3+2",
            Fact::Unknown,
        ),
    ] {
        let snapshot = parse_tournament_xlsx(
            bytes,
            Some(TableKind::Standings),
            &ChessResultsContext::default(),
            &ParseLimits::default(),
        )
        .unwrap();
        assert_eq!(snapshot.metadata.time_control.as_deref(), Some(raw));
        assert_eq!(snapshot.time_control, expected);
    }
}
