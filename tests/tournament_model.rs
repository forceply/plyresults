use plyresults::{
    ChessResultsRef, ParseLimits, TableKind, parse_xlsx_as_with_limits, tournament::*,
};
const FIXTURES: &[(&[u8], TableKind, u32)] = &[
    (
        include_bytes!("../fixtures/admitted/team-standings-annotated.xlsx"),
        TableKind::Standings,
        1,
    ),
    (
        include_bytes!("../fixtures/admitted/individual-standings-multilingual-de.xlsx"),
        TableKind::Standings,
        1,
    ),
    (
        include_bytes!("../fixtures/admitted/starting-list-individual.xlsx"),
        TableKind::StartingList,
        0,
    ),
    (
        include_bytes!("../fixtures/admitted/team-pairings-art2.xlsx"),
        TableKind::TeamPairings,
        2,
    ),
    (
        include_bytes!("../fixtures/admitted/board-pairings-art3.xlsx"),
        TableKind::BoardPairings,
        3,
    ),
    (
        include_bytes!("../fixtures/admitted/individual-pairings-art2.xlsx"),
        TableKind::IndividualPairings,
        2,
    ),
    (
        include_bytes!("../fixtures/admitted/round-schedule-art14.xlsx"),
        TableKind::RoundSchedule,
        14,
    ),
    (
        include_bytes!("../fixtures/admitted/player-history-inline-color.xlsx"),
        TableKind::PlayerHistory,
        9,
    ),
];
fn context(art: u32, retain: bool) -> ChessResultsContext {
    ChessResultsContext {
        reference: Some(ChessResultsRef {
            tnr: "12345".into(),
            art,
            round: None,
            language: 1,
        }),
        retain_provider_details: retain,
        ..Default::default()
    }
}
#[test]
fn every_sheet_round_trips_exact_legacy_and_lean_view() {
    for &(bytes, kind, art) in FIXTURES {
        let legacy = parse_xlsx_as_with_limits(bytes, kind, &ParseLimits::default()).unwrap();
        let rich = parse_tournament_xlsx(
            bytes,
            Some(kind),
            &context(art, true),
            &ParseLimits::default(),
        )
        .unwrap();
        let lean = parse_tournament_xlsx(
            bytes,
            Some(kind),
            &context(art, false),
            &ParseLimits::default(),
        )
        .unwrap();
        assert_eq!(rich.view, lean.view);
        assert_eq!(rich.source, lean.source);
        assert_eq!(rich.metadata, lean.metadata);
        assert_eq!(rich.warnings, lean.warnings);
        assert!(!rich.omitted_provider_detail);
        assert!(lean.omitted_provider_detail);
        assert!(lean.provider_details.is_none());
        assert_eq!(rich.source.authority, Authority::OfficialPublished);
        assert_eq!(rich.source.support, SupportLevel::OfficiallySupported);
        assert!(
            matches!(rich.provider_details,Some(ProviderDetails::ChessResults{sheet,..}) if sheet==legacy)
        );
        assert_eq!(
            serde_json::from_slice::<TournamentSnapshot>(&serde_json::to_vec(&lean).unwrap())
                .unwrap(),
            lean
        );
    }
}
#[test]
fn scores_are_exact_and_uncertainty_is_not_zero() {
    for (raw, coefficient, scale) in [
        ("0", "0", 0),
        ("0.00", "0", 2),
        ("1½", "15", 1),
        ("½", "5", 1),
        ("-0.25", "-25", 2),
        ("9007199254740993.0020", "90071992547409930020", 4),
    ] {
        let v = ScoreText::new(raw.into());
        assert_eq!(v.raw, raw);
        assert_eq!(
            v.decimal,
            Fact::Value(ExactDecimal {
                coefficient: coefficient.into(),
                scale
            })
        );
    }
    for raw in ["?", "1,234", "+--", "1e3", "abc", "1.2.3"] {
        assert_eq!(ScoreText::new(raw.into()).decimal, Fact::Unknown);
    }
    assert_ne!(
        Fact::<ScoreText>::Missing,
        Fact::Value(ScoreText::new("0".into()))
    );
    assert_ne!(Fact::<ScoreText>::Unknown, Fact::NotApplicable);
}
#[test]
fn official_individual_pairings_preserve_results_and_byes() {
    let s = parse_tournament_xlsx(
        FIXTURES[5].0,
        Some(TableKind::IndividualPairings),
        &context(2, false),
        &ParseLimits::default(),
    )
    .unwrap();
    let TournamentView::Pairings { rounds, .. } = s.view else {
        panic!()
    };
    assert!(rounds.iter().enumerate().all(|(i, r)| r.round.order == i));
    let games: Vec<_> = rounds.iter().flat_map(|r| &r.games).collect();
    assert!(
        games
            .iter()
            .any(|g| g.status == GameStatus::Played && matches!(g.outcome, Fact::Value(_)))
    );
    assert!(
        games
            .iter()
            .filter(|g| g.status == GameStatus::Bye)
            .all(|g| g.outcome == Fact::NotApplicable)
    );
    assert!(games.iter().all(|g| g.provider_id == Fact::Missing));
}
#[test]
fn source_context_is_validated_and_unknown_scope_not_invented() {
    let local = parse_tournament_xlsx(
        FIXTURES[0].0,
        Some(TableKind::Standings),
        &Default::default(),
        &ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(local.source.event_id, Fact::Missing);
    assert_eq!(local.source.authority, Authority::SourceReported);
    assert_eq!(local.source.coverage, Coverage::Unknown);
    assert_eq!(
        parse_tournament_xlsx(
            FIXTURES[0].0,
            Some(TableKind::Standings),
            &context(2, false),
            &ParseLimits::default()
        )
        .unwrap_err()
        .detail
        .as_deref(),
        Some("snapshot_view_mismatch")
    );
    let c = ChessResultsContext {
        revision: Some("x".repeat(100)),
        ..Default::default()
    };
    let limits = ParseLimits {
        max_cell_bytes: 20,
        ..Default::default()
    };
    assert_eq!(
        parse_tournament_xlsx(FIXTURES[0].0, Some(TableKind::Standings), &c, &limits)
            .unwrap_err()
            .detail
            .as_deref(),
        Some("snapshot_context_limit")
    );
    assert_eq!(
        provider_support()
            .iter()
            .map(|p| p.level)
            .collect::<Vec<_>>(),
        vec![
            SupportLevel::OfficiallySupported,
            SupportLevel::UnofficiallySupported,
            SupportLevel::Experimental,
            SupportLevel::Experimental,
            SupportLevel::Experimental
        ]
    );
    assert!(provider_support().iter().all(|p| !p.fetch_supported));
}
#[cfg(feature = "room-json")]
#[test]
fn experimental_rooms_same_primitives_never_official_or_name_joined() {
    use plyresults::room::{RoomLimits, derive_chesscom_room_json};
    for bytes in [
        include_bytes!("../fixtures/room/individual.json").as_slice(),
        include_bytes!("../fixtures/room/team.json").as_slice(),
    ] {
        let ctx = ExperimentalRoomContext {
            retain_provider_details: true,
            include_observations: true,
            event_id: Some("synthetic".into()),
            ..Default::default()
        };
        let rich = parse_experimental_chesscom_room(bytes, &ctx, &RoomLimits::default()).unwrap();
        let lean = parse_experimental_chesscom_room(
            bytes,
            &ExperimentalRoomContext {
                retain_provider_details: false,
                ..ctx
            },
            &RoomLimits::default(),
        )
        .unwrap();
        assert!(lean.observed.is_none());
        assert!(rich.observed.is_some());
        assert_eq!(rich.observed_games, lean.observed_games);
        assert_eq!(rich.observed_participants, lean.observed_participants);
        let selected = parse_experimental_chesscom_room(
            bytes,
            &ExperimentalRoomContext {
                event_id: Some("synthetic".into()),
                requested_views: Some(vec![RoomViewKind::Standings]),
                ..Default::default()
            },
            &RoomLimits::default(),
        )
        .unwrap();
        assert_eq!(selected.views[0], lean.views[0]);
        assert_eq!(selected.warnings, lean.warnings);
        assert!(selected.observed_games.is_none());
        let legacy = derive_chesscom_room_json(bytes, &RoomLimits::default()).unwrap();
        assert_eq!(legacy.derivation, rich.derivation);
        assert!(!rich.derivation.authoritative);
        assert_eq!(rich.views.len(), 4);
        for (r, l) in rich.views.iter().zip(&lean.views) {
            assert_eq!(r.source.support, SupportLevel::UnofficiallySupported);
            assert_eq!(r.source.authority, Authority::DerivedProvisional);
            assert_eq!(r.view, l.view);
            assert!(l.provider_details.is_none());
            assert!(matches!(
                r.provider_details,
                Some(ProviderDetails::ChessComDerived { .. })
            ));
        }
        let TournamentView::Standings { rows, .. } = &rich.views[0].view else {
            panic!()
        };
        assert_eq!(rows.len(), legacy.standings.rows.len());
        if legacy.standings.kind == plyresults::EventKind::Player {
            assert!(
                rows.iter()
                    .all(|r| matches!(r.participant.provider_id, Fact::Value(_)))
            );
        } else {
            assert!(
                rows.iter()
                    .all(|r| r.participant.provider_id == Fact::Missing)
            );
        }
        assert!(
            rich.observed_games
                .as_ref()
                .unwrap()
                .iter()
                .all(|g| matches!(g.game.provider_id, Fact::Value(_)))
        );
        assert_eq!(
            serde_json::from_slice::<ExperimentalRoomSnapshot>(&serde_json::to_vec(&lean).unwrap())
                .unwrap(),
            lean
        );
    }
    let x = parse_experimental_chesscom_room(
        include_bytes!("../fixtures/room/individual.json"),
        &ExperimentalRoomContext {
            include_observations: true,
            ..Default::default()
        },
        &RoomLimits::default(),
    )
    .unwrap();
    let roster = x.observed_participants.as_ref().unwrap();
    assert_eq!(roster[0].name, roster[1].name);
    assert_ne!(roster[0].provider_id, roster[1].provider_id);
    let selected = parse_experimental_chesscom_room(
        include_bytes!("../fixtures/room/individual.json"),
        &ExperimentalRoomContext {
            requested_views: Some(vec![RoomViewKind::Standings]),
            ..Default::default()
        },
        &RoomLimits::default(),
    )
    .unwrap();
    assert_eq!(selected.views.len(), 1);
    assert_eq!(selected.views[0], x.views[0]);
    assert!(
        selected.observed_games.is_none()
            && selected.observed_participants.is_none()
            && selected.observed_rounds.is_none()
    );
    let duplicate = ExperimentalRoomContext {
        requested_views: Some(vec![RoomViewKind::Standings, RoomViewKind::Standings]),
        ..Default::default()
    };
    assert_eq!(
        parse_experimental_chesscom_room(
            include_bytes!("../fixtures/room/individual.json"),
            &duplicate,
            &RoomLimits::default()
        )
        .unwrap_err()
        .detail
        .as_deref(),
        Some("snapshot_view_selection")
    );
    assert!(
        parse_experimental_chesscom_room(
            include_bytes!("../fixtures/room/ambiguous.json"),
            &Default::default(),
            &RoomLimits::default()
        )
        .is_err()
    );
    let unsafe_number =
        br#"{"name":"synthetic","players":[{"username":"x","rating":9007199254740993}]}"#;
    assert_eq!(
        parse_experimental_chesscom_room(
            unsafe_number,
            &Default::default(),
            &RoomLimits::default()
        )
        .unwrap_err()
        .detail
        .as_deref(),
        Some("snapshot_numeric_range")
    );
}
#[test]
fn design_level_future_facts_round_trip_without_provider_admission() {
    let p = Participant {
        team_name: Fact::Missing,
        kind: plyresults::EventKind::Player,
        name: Fact::Value("Same name".into()),
        provider_id: Fact::Value("007".into()),
        id_namespace: Fact::Value(IdentityNamespace::FideTrfSeed),
        fide_id: Fact::Missing,
        title: Fact::Missing,
        rating: Fact::Value("0".into()),
        federation: Fact::Unknown,
        club_or_city: Fact::NotApplicable,
    };
    let r = Round {
        provider_id: Fact::Value("round-id".into()),
        alternate_id: Fact::Missing,
        order: 0,
        identifier: Fact::Value("Final A".into()),
        label: Fact::Missing,
        scheduled: ScheduleTime {
            timestamp: Fact::Value("2026-12-28T15:00:00+02:00".into()),
            end_timestamp: Fact::Missing,
            date: Fact::Missing,
            time: Fact::Missing,
            timezone: Fact::Value("Europe/Athens".into()),
        },
        status: Fact::Unknown,
    };
    let g = Game {
        provider_id: Fact::Missing,
        board: Fact::Missing,
        first: Side {
            raw_label: Fact::Missing,
            participant: Fact::Value(p),
            color: Fact::Unknown,
            points: Fact::Missing,
        },
        second: Side {
            raw_label: Fact::Missing,
            participant: Fact::NotApplicable,
            color: Fact::NotApplicable,
            points: Fact::Missing,
        },
        status: GameStatus::Withdrawn,
        result: Fact::Unknown,
        outcome: Fact::NotApplicable,
    };
    let view = TournamentView::Pairings {
        participant_kind: plyresults::EventKind::Player,
        rounds: vec![RoundPairings {
            round: r,
            games: vec![g],
            matches: vec![],
        }],
    };
    let wire = serde_json::to_value(&view).unwrap();
    let game = &wire["rounds"][0]["games"][0];
    assert!(game.get("board").is_none());
    assert_eq!(game["result"]["state"], "unknown");
    assert_eq!(game["outcome"]["state"], "not_applicable");
    assert_eq!(
        game["first"]["participant"]["value"]["rating"]["value"],
        "0"
    );
    assert_eq!(
        serde_json::from_slice::<TournamentView>(&serde_json::to_vec(&view).unwrap()).unwrap(),
        view
    );
}

#[cfg(feature = "room-json")]
#[test]
fn cross_provider_canonical_parity_and_events_api_namespaces() {
    use plyresults::room::RoomLimits;
    // 1. Chess-results official XLSX individual standings vs Chess.com Events API Swiss standings
    let xlsx_bytes =
        include_bytes!("../fixtures/admitted/individual-standings-multilingual-de.xlsx");
    let cr_snap = parse_tournament_xlsx(
        xlsx_bytes,
        Some(plyresults::TableKind::Standings),
        &ChessResultsContext::default(),
        &ParseLimits::default(),
    )
    .unwrap();
    let cc_bytes = include_bytes!("../fixtures/room/events-swiss-bye-override.json");
    let cc_env = parse_experimental_chesscom_room(
        cc_bytes,
        &ExperimentalRoomContext {
            include_observations: true,
            event_id: Some("synthetic-events-swiss".into()),
            ..Default::default()
        },
        &RoomLimits::default(),
    )
    .unwrap();
    let cc_standings = cc_env
        .views
        .iter()
        .find(|v| matches!(v.view, TournamentView::Standings { .. }))
        .unwrap();

    // Shared schema version and distinct honest provenance
    assert_eq!(cr_snap.schema_version, cc_standings.schema_version);
    assert_eq!(cr_snap.source.provider, TournamentProvider::ChessResults);
    assert_eq!(cr_snap.source.support, SupportLevel::OfficiallySupported);
    assert_eq!(cc_standings.source.provider, TournamentProvider::ChessCom);
    assert_eq!(
        cc_standings.source.support,
        SupportLevel::UnofficiallySupported
    );
    assert_eq!(
        cc_standings.source.input_contract,
        ProviderInputContract::UnofficialProviderEnvelope
    );
    assert_eq!(cc_standings.source.authority, Authority::DerivedProvisional);

    let (
        TournamentView::Standings {
            participant_kind: cr_kind,
            ..
        },
        TournamentView::Standings {
            participant_kind: cc_kind,
            rows: cc_rows,
            match_points_meaning,
            ..
        },
    ) = (&cr_snap.view, &cc_standings.view)
    else {
        panic!("expected standings views");
    };
    assert_eq!(*cr_kind, plyresults::EventKind::Player);
    assert_eq!(*cc_kind, plyresults::EventKind::Player);
    assert_eq!(*match_points_meaning, Fact::Missing);
    assert!(cc_rows.iter().all(|r| r.match_points == Fact::Missing));

    // Observed players/games carry ChessComPlayerId namespace (never synthesized usernames)
    let obs_games = cc_env.observed_games.as_ref().unwrap();
    assert_eq!(obs_games.len(), 6);
    let bye_game = obs_games
        .iter()
        .find(|g| g.game.provider_id == Fact::Value("5002".into()))
        .unwrap();
    assert_eq!(bye_game.game.status, GameStatus::Bye);
    assert_eq!(bye_game.game.second.participant, Fact::NotApplicable);
    if let Fact::Value(p) = &bye_game.game.first.participant {
        assert_eq!(p.provider_id, Fact::Value("203".into()));
        assert_eq!(
            p.id_namespace,
            Fact::Value(IdentityNamespace::ChessComPlayerId)
        );
    } else {
        panic!("expected white participant on bye game");
    }

    // Round-trip serialization parity
    assert_eq!(
        serde_json::from_slice::<TournamentSnapshot>(&serde_json::to_vec(cc_standings).unwrap())
            .unwrap(),
        *cc_standings
    );
}

#[test]
fn scoped_room_capability_evidence_does_not_claim_official_or_live_support() {
    let caps = chesscom_room_capabilities();
    assert!(
        caps.iter()
            .any(|c| c.format == RoomCapabilityFormat::IndividualSwiss
                && c.capability == RoomCapabilityKind::ObservedTables
                && c.evidence == RoomCapabilityEvidence::Verified)
    );
    assert!(
        caps.iter()
            .filter(|c| matches!(
                c.capability,
                RoomCapabilityKind::OfficialRanking | RoomCapabilityKind::LiveTransport
            ))
            .all(|c| c.evidence == RoomCapabilityEvidence::Unsupported)
    );
    assert!(
        caps.iter()
            .filter(|c| c.capability == RoomCapabilityKind::ProvisionalRanking)
            .all(|c| c.evidence != RoomCapabilityEvidence::Verified)
    );
    assert!(provider_support().iter().all(|p| !p.fetch_supported));
    assert_eq!(
        serde_json::from_slice::<Vec<RoomCapability>>(&serde_json::to_vec(&caps).unwrap()).unwrap(),
        caps
    );
}

#[test]
fn three_tier_provider_support_is_independent_of_acquisition_and_fact_authority() {
    use ProviderInputContract::*;
    use ProviderParserEvidence::*;
    use SupportLevel::*;
    use TournamentProvider::*;
    let support = provider_support();
    let expected = [
        (
            ChessResults,
            OfficiallySupported,
            DocumentedProviderExport,
            QualifiedWithinScope,
        ),
        (
            ChessCom,
            UnofficiallySupported,
            UnofficialProviderEnvelope,
            QualifiedWithinScope,
        ),
        (Lichess, Experimental, Unspecified, NotImplemented),
        (FideTrf, Experimental, Unspecified, NotImplemented),
        (SwissManager, Experimental, Unspecified, NotImplemented),
    ];
    assert_eq!(support.len(), expected.len());
    for (actual, (provider, level, input_contract, parser_evidence)) in support.iter().zip(expected)
    {
        assert_eq!(
            (
                actual.provider,
                actual.level,
                actual.input_contract,
                actual.parser_evidence
            ),
            (provider, level, input_contract, parser_evidence)
        );
        assert!(!actual.fetch_supported);
        assert!(!actual.scope.is_empty());
    }
    let wire = serde_json::to_value(&support).unwrap();
    assert_eq!(wire[0]["level"], "officially_supported");
    assert_eq!(wire[0]["input_contract"], "documented_provider_export");
    assert_eq!(wire[1]["level"], "unofficially_supported");
    assert_eq!(wire[1]["input_contract"], "unofficial_provider_envelope");
    assert_eq!(wire[2]["level"], "experimental");
    assert_eq!(wire[2]["parser_evidence"], "not_implemented");
    assert_eq!(
        serde_json::from_value::<Vec<ProviderSupport>>(wire).unwrap(),
        support
    );

    // Legacy stored metadata can be read, without inventing an input path,
    // a qualified parser, or promoting previously experimental snapshots.
    for (legacy, expected) in [
        ("verified", OfficiallySupported),
        ("experimental", Experimental),
        ("planned", Experimental),
    ] {
        let value = serde_json::json!({"provider":if legacy=="verified" {"chess_results"} else {"chess_com"},"level":legacy,"scope":"legacy","fetch_supported":false});
        let parsed: ProviderSupport = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.level, expected);
        assert_eq!(parsed.input_contract, Unspecified);
        assert_eq!(parsed.parser_evidence, Unknown);
    }
    let local = parse_tournament_xlsx(
        FIXTURES[0].0,
        Some(TableKind::Standings),
        &ChessResultsContext::default(),
        &ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(local.schema_version, 2);
    assert_eq!(local.source.support, OfficiallySupported);
    assert_eq!(local.source.input_contract, DocumentedProviderExport);
    assert_eq!(local.source.authority, Authority::SourceReported);
    assert_eq!(local.source.coverage, Coverage::Unknown);
    let mut v1 = serde_json::to_value(local).unwrap();
    v1["schema_version"] = serde_json::json!(1);
    v1["source"]["support"] = serde_json::json!("verified");
    v1["source"]
        .as_object_mut()
        .unwrap()
        .remove("input_contract");
    let legacy: TournamentSnapshot = serde_json::from_value(v1).unwrap();
    assert_eq!(legacy.schema_version, 2);
    let migrated = serde_json::to_value(&legacy).unwrap();
    assert_eq!(migrated["schema_version"], 2);
    assert_eq!(migrated["source"]["input_contract"], "unspecified");
    let mut future = migrated.clone();
    future["schema_version"] = serde_json::json!(999);
    assert!(serde_json::from_value::<TournamentSnapshot>(future).is_err());
    assert_eq!(legacy.source.input_contract, Unspecified);
    assert_eq!(legacy.source.authority, Authority::SourceReported);
}
