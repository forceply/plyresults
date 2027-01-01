#![cfg(feature = "room-json")]
use plyresults::{
    ErrorCode,
    catalogue::{
        CatalogueKind as Kind, CatalogueLimits as Limits, CatalogueScope as Scope,
        CompetitionKind as Competition, classify_chesscom_catalogue_json as classify,
    },
};
use serde_json::{Value, json};
fn run(value: Value) -> plyresults::catalogue::CatalogueObservation {
    classify(&serde_json::to_vec(&value).unwrap(), &Limits::default()).unwrap()
}
fn bad(value: Value) -> plyresults::PlyResultsError {
    classify(&serde_json::to_vec(&value).unwrap(), &Limits::default()).unwrap_err()
}
#[test]
fn dated_child_rooms_are_not_rounds() {
    let row = run(
        json!({"index":{"id":9007199254740993u64,"slug":"series","name":"Training events","startAt":"2026-12-01T00:00:00Z","endDate":1800000000000i64},"rooms":[{"id":101,"slug":"june-swiss","name":"June Swiss","startTime":1750000000,"eventType":"swiss"},{"id":"102","slug":"nov-match","name":"November match","endAt":"2026-11-01T00:00:00Z","eventType":"team-match","expectedBoards":4}]}),
    );
    assert_eq!(row.kind, Kind::Index);
    assert_eq!(row.scope, Scope::Detail);
    let parent = row.identity.unwrap();
    assert_eq!(parent.id.as_deref(), Some("9007199254740993"));
    assert_eq!(parent.competition, Competition::Unknown);
    let kids = row.children.unwrap();
    assert_eq!(kids.len(), 2);
    assert_eq!(kids[0].slug, "june-swiss");
    assert_eq!(kids[0].start_time, Some(1750000000));
    assert_eq!(kids[0].end_at, None);
    assert_eq!(kids[0].competition, Competition::Individual);
    assert_eq!(kids[1].slug, "nov-match");
    assert_eq!(kids[1].start_at, None);
    assert_eq!(kids[1].expected_boards, Some(4));
    assert_eq!(kids[1].competition, Competition::Team);
    assert_eq!(row.advertised_room_ids, None);
}
#[test]
fn summary_references_and_empty_details_are_distinct() {
    let row =
        run(json!({"event":{"slug":"series","name":"Series","type":"index","roomIds":"101|102"}}));
    assert_eq!(row.kind, Kind::Index);
    assert_eq!(
        row.provider,
        plyresults::tournament::TournamentProvider::ChessCom
    );
    assert_eq!(
        row.identity.as_ref().unwrap().source_type.as_deref(),
        Some("index")
    );
    assert_eq!(row.scope, Scope::Summary);
    assert_eq!(row.children, None);
    assert_eq!(row.advertised_room_ids.unwrap(), ["101", "102"]);
    let row = run(json!({"index":{"slug":"series","name":"Series"},"rooms":[]}));
    assert_eq!(row.kind, Kind::Index);
    assert_eq!(row.children, Some(vec![]));
    let row = run(
        json!({"event":{"slug":"series","name":"Series","roomIds":"101|102","rooms":[{"id":101,"slug":"first","name":"First"}]}}),
    );
    assert_eq!(row.kind, Kind::Index);
    assert_eq!(row.children.unwrap().len(), 1); // observed subset, no completeness claim.
}
#[test]
fn no_inference_from_labels_or_missing_games() {
    for input in [
        json!({"event":{"slug":"x","name":"Team Swiss index June","roomIds":"101"}}),
        json!({"slug":"x","name":"Tournament","rounds":[{"name":"Round one"}],"games":[]}),
        json!({"slug":"x","name":"Unknown","rooms":[]}),
        json!({}),
    ] {
        assert_eq!(run(input).kind, Kind::Unknown);
    }
}
#[test]
fn room_shape_and_competition_are_independent() {
    for (et, fm, expected) in [
        ("team", "swiss", Competition::Team),
        (
            "team-round-robin",
            "future-unqualified-format",
            Competition::Team,
        ),
        ("team-knockout", "", Competition::Team),
        ("individual", "swiss", Competition::Individual),
        ("swiss", "", Competition::Individual),
        ("knockout", "", Competition::Individual),
        ("some-team-label", "unknown", Competition::Unknown),
        ("some-team-label", "swiss", Competition::Unknown),
        ("swiss", "unqualified-team-variant", Competition::Unknown),
        ("individual", "unqualified", Competition::Individual),
        ("team", "unqualified", Competition::Team),
        ("room", "swiss", Competition::Individual),
        ("", "swiss", Competition::Individual),
        ("", "", Competition::Unknown),
        ("individual", "team-swiss", Competition::Conflicting),
        ("team-swiss", "knockout", Competition::Conflicting),
        ("swiss", "knockout", Competition::Conflicting),
    ] {
        let row = run(
            json!({"room":{"slug":"test","name":"Example","eventType":et,"format":fm,"expectedBoards":4},"rounds":[],"games":[],"players":[]}),
        );
        assert_eq!((row.kind, row.scope), (Kind::Room, Scope::Detail));
        assert_eq!(row.children, None);
        let identity = row.identity.unwrap();
        assert_eq!(identity.competition, expected, "{et}/{fm}");
        assert_eq!(identity.event_type.as_deref(), Some(et));
        assert_eq!(identity.format.as_deref(), Some(fm));
    }
    let row = run(
        json!({"room":{"slug":"test","name":"Team in display title","expectedBoards":4},"rounds":[{"id":1}]}),
    );
    assert_eq!(row.identity.unwrap().competition, Competition::Unknown);
}
#[test]
fn contradictory_shapes_and_unadvertised_children_are_rejected() {
    let parent = json!({"slug":"series","name":"Series"});
    for value in [
        json!({"index":parent,"room":parent}),
        json!({"room":parent,"rooms":[{"slug":"other","name":"Other"}]}),
        json!({"event":{"slug":"series","name":"Series","type":"room","roomIds":"1|2"}}),
        json!({"index":{"slug":"series","name":"Series","roomIds":"11|12"},"rooms":[{"id":13,"slug":"other","name":"Unknown"}]}),
        json!({"index":parent,"rooms":[{"slug":"series","name":"Cycle"}]}),
        json!({"index":parent,"rooms":[{"slug":"x","name":"A"},{"slug":"x","name":"B"}]}),
        json!({"index":parent,"rooms":[{"id":1,"slug":"a","name":"A"},{"id":"01","slug":"b","name":"B"}]}),
        json!({"index":parent,"rooms":[{"slug":"x","name":"Nested index","type":"index"}]}),
    ] {
        assert_eq!(bad(value).code, ErrorCode::ShapeChanged);
    }
}
#[test]
fn actual_arrays_objects_and_duplicate_fields_are_strict() {
    for bytes in [
        b"[]".as_slice(),
        br#"{"room":[]}"#,
        br#"{"index":{"slug":"x","name":"X"},"rooms":[[]]}"#,
        br#"{"room":{"slug":"x","slug":"y","name":"X"}}"#,
        br#"{"index":{"slug":"x","name":"X"},"rooms":1}"#,
        br#"{"room":{"slug":"x","name":"X"}} trailing"#,
    ] {
        assert_eq!(
            classify(bytes, &Limits::default()).unwrap_err().code,
            ErrorCode::InvalidInput
        );
    }
    assert_eq!(
        bad(json!({"room":{"slug":"../path","name":"Unsafe"}})).code,
        ErrorCode::InvalidInput
    );
    assert_eq!(
        bad(json!({"room":{"slug":"x","name":"Name","startTime":9007199254740992u64}})).code,
        ErrorCode::InvalidInput
    );
}
#[test]
fn bounded_input_children_and_text() {
    let value = json!({"index":{"slug":"x","name":"X"},"rooms":[{"slug":"a","name":"A"},{"slug":"b","name":"B"}]});
    let bytes = serde_json::to_vec(&value).unwrap();
    for limits in [
        Limits {
            max_json_bytes: bytes.len() - 1,
            ..Limits::default()
        },
        Limits {
            max_children: 1,
            ..Limits::default()
        },
        Limits {
            max_field_bytes: 0,
            ..Limits::default()
        },
    ] {
        assert_eq!(
            classify(&bytes, &limits).unwrap_err().code,
            ErrorCode::ResourceLimit
        );
    }
    let children = (0..1025)
        .map(|i| json!({"slug":format!("room-{i}"),"name":"Child"}))
        .collect::<Vec<_>>();
    let bytes =
        serde_json::to_vec(&json!({"index":{"slug":"series","name":"Series"},"rooms":children}))
            .unwrap();
    assert_eq!(
        classify(
            &bytes,
            &Limits {
                max_children: 1024,
                ..Limits::default()
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::ResourceLimit
    );
}
#[test]
fn ignored_payload_does_not_leak_or_become_round_data() {
    let obs = run(
        json!({"room":{"slug":"actual","name":"Single","eventType":"swiss"},"rounds":[{"id":42,"slug":"one"}],"players":[{"sensitive":"unprojected"}],"games":[{"pgn":"unprojected"}]}),
    );
    assert_eq!(obs.kind, Kind::Room);
    assert_eq!(obs.children, None);
    assert!(!serde_json::to_string(&obs).unwrap().contains("unprojected"));
}

#[test]
fn current_admitted_room_fixture_classes_are_preserved() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/room");
    let mut count = 0;
    for entry in std::fs::read_dir(fixture).unwrap() {
        let path = entry.unwrap().path();
        if !path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("events-")
        {
            continue;
        }
        let bytes = std::fs::read(path).unwrap();
        let row = classify(&bytes, &Limits::default()).unwrap();
        assert_eq!(row.kind, Kind::Room);
        assert_eq!(row.scope, Scope::Detail);
        assert_eq!(row.children, None);
        let identity = row.identity.unwrap();
        assert!(matches!(
            identity.competition,
            Competition::Individual | Competition::Team
        ));
        count += 1;
    }
    assert!(count >= 13);
}

#[test]
fn explicit_wrapper_tolerates_non_authoritative_outer_metadata_and_empty_rooms() {
    let row = run(
        json!({"id":7,"slug":"actual","name":"Outer label","status":"ok","startTime":1000,"type":"room","rooms":[],
        "room":{"id":"7","slug":"actual","name":"Nested room","eventType":"team-match","status":"scheduled","startTime":2000,"rooms":[]},"games":[]}),
    );
    let identity = row.identity.unwrap();
    assert_eq!(row.kind, Kind::Room);
    assert_eq!(row.children, None);
    assert_eq!(identity.name, "Nested room");
    assert_eq!(identity.status.as_deref(), Some("scheduled"));
    assert_eq!(identity.start_time, Some(2000));
    assert_eq!(identity.competition, Competition::Team);
    for input in [
        json!({"slug":"other","room":{"slug":"actual","name":"Actual"}}),
        json!({"id":9,"room":{"id":7,"slug":"actual","name":"Actual"}}),
        json!({"type":"index","room":{"slug":"actual","name":"Actual"}}),
        json!({"room":{"slug":"actual","name":"Actual"},"roomIds":"7|8"}),
        json!({"index":{"slug":"series","name":"Series","rooms":[{"slug":"a","name":"A"}]},"rooms":[{"slug":"b","name":"B"}]}),
    ] {
        assert_eq!(bad(input).code, ErrorCode::ShapeChanged);
    }
    let row = run(
        json!({"type":"index","roomIds":"1|2","index":{"slug":"series","name":"Nested index","rooms":[{"id":1,"slug":"a","name":"A"}]},"rooms":[{"id":"1","slug":"a","name":"A"}]}),
    );
    assert_eq!(row.kind, Kind::Index);
    assert_eq!(row.children.unwrap().len(), 1);
    assert_eq!(row.advertised_room_ids.unwrap(), ["1", "2"]);
    let row = run(json!({"status":"ok","startDate":1000,"room":{"slug":"actual","name":"Actual"}}));
    assert_eq!(row.identity.unwrap().start_date, None);
}

#[test]
fn borrowed_outer_transport_metadata_and_numeric_singleton_are_safe() {
    let nested = run(
        json!({"id":"007","slug":"actual","status":200,"startDate":"transport-time","name":{"request":"label"},"format":["transport"],"roomIds":7,
       "room":{"id":7,"slug":"actual","name":"Actual","status":"scheduled","roomIds":"007","eventType":"team"}}),
    );
    assert_eq!(nested.kind, Kind::Room);
    assert_eq!(nested.children, None);
    assert_eq!(nested.advertised_room_ids.unwrap(), ["007"]);
    let identity = nested.identity.unwrap();
    assert_eq!(identity.id.as_deref(), Some("7"));
    assert_eq!(identity.status.as_deref(), Some("scheduled"));
    assert_eq!(identity.start_date, None);
    assert_eq!(identity.competition, Competition::Team);
    let summary = run(json!({"event":{"slug":"x","name":"X","roomIds":123u64}}));
    assert_eq!(summary.kind, Kind::Unknown);
    assert_eq!(summary.advertised_room_ids.unwrap(), ["123"]);
    let flat = run(
        json!({"slug":"x","name":"X","type":"room","eventType":"team-match","roomIds":123u64,"startTime":1750000000000i64,"status":"scheduled","games":[]}),
    );
    assert_eq!(flat.kind, Kind::Room);
    assert_eq!(flat.scope, Scope::Unspecified);
    assert_eq!(flat.identity.unwrap().start_time, Some(1750000000000));
    for input in [
        json!({"event":{"slug":"x","name":"X","roomIds":0}}),
        json!({"event":{"slug":"x","name":"X","roomIds":-1}}),
        json!({"event":{"slug":"x","name":"X","roomIds":"18446744073709551616"}}),
        json!({"type":"room","slug":"x","name":"X","status":200}),
    ] {
        assert_eq!(bad(input).code, ErrorCode::InvalidInput);
    }
    for bytes in [
        br#"{"room":{"slug":"x","name":"X"},"status":200,"status":201}"#.as_slice(),
        br#"{"event":{"slug":"x","name":"X","roomIds":18446744073709551616}}"#,
        br#"{"event":{"slug":"x","name":"X","roomIds":1,"roomIds":"1"}}"#,
    ] {
        assert_eq!(
            classify(bytes, &Limits::default()).unwrap_err().code,
            ErrorCode::InvalidInput
        );
    }
    assert_eq!(
        bad(json!({"room":{"slug":"x","name":"X","roomIds":"7"},"roomIds":8})).code,
        ErrorCode::ShapeChanged
    );
    let row = run(
        json!({"index":{"slug":"x","name":"X","rooms":[{"id":"007","slug":"a","name":"A"}]},"rooms":[{"id":7,"slug":"a","name":"A"}]}),
    );
    assert_eq!(row.children.unwrap()[0].id.as_deref(), Some("007"));
}
