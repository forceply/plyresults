use plyresults::{
    ChessResultsRef, PairingsTable, ParseLimits, PlyResultsError, TableKind,
    build_chess_results_export_url, classify_export_response, clean_team_name,
    derive_player_schedule_from_individual_pairings, derive_player_schedule_from_team_pairings,
    derive_round_schedule_from_pairings, derive_team_schedule, is_allowed_chess_results_host,
    merge_pairings_with_boards, parse_chess_results_url, parse_xlsx_as_with_limits,
    parse_xlsx_auto_with_limits, parse_xlsx_board_pairings_with_limits,
    parse_xlsx_individual_pairings_with_limits, parse_xlsx_player_history_with_limits,
    parse_xlsx_round_schedule_with_limits, parse_xlsx_standings_with_limits,
    parse_xlsx_starting_list_with_limits, parse_xlsx_team_pairings_with_limits,
    read_xlsx_sheet_with_limits,
};
use serde::Serialize;
use std::env;
use std::fs;
use std::io::{self, Read};

#[derive(Serialize)]
struct Envelope<T: Serialize> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<PlyResultsError>,
}

fn emit<T: Serialize>(res: Result<T, PlyResultsError>) {
    let env = match res {
        Ok(v) => Envelope {
            ok: true,
            value: Some(v),
            error: None,
        },
        Err(e) => Envelope {
            ok: false,
            value: None,
            error: Some(e),
        },
    };
    println!("{}", serde_json::to_string(&env).unwrap());
}

fn parse_limits(arg: Option<&str>) -> ParseLimits {
    match arg {
        Some(raw) if !raw.trim().is_empty() && raw != "-" => {
            serde_json::from_str(raw).expect("valid ParseLimits JSON")
        }
        _ => ParseLimits::default(),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let op = args.get(1).map(String::as_str).unwrap_or("");
    match op {
        "provider_support" => emit(Ok(plyresults::tournament::provider_support())),
        "normalize_time_control" => {
            let provider =
                serde_json::from_value(serde_json::Value::String(args[2].clone())).unwrap();
            let raw: Option<String> = serde_json::from_str(&args[3]).unwrap();
            emit(Ok(plyresults::normalize_time_control(
                raw.as_deref(),
                provider,
            )));
        }
        "room_capabilities" => emit(Ok(plyresults::tournament::chesscom_room_capabilities())),
        "canonical" => {
            let bytes = fs::read(&args[2]).unwrap();
            let kind: Option<TableKind> = if args[3] == "auto" {
                None
            } else {
                Some(serde_json::from_value(serde_json::Value::String(args[3].clone())).unwrap())
            };
            let context = serde_json::from_str(&args[4]).unwrap();
            let limits = parse_limits(args.get(5).map(String::as_str));
            emit(plyresults::tournament::parse_tournament_xlsx(
                &bytes, kind, &context, &limits,
            ));
        }
        "canonical_merge" => {
            let team = fs::read(&args[2]).unwrap();
            let boards = fs::read(&args[3]).unwrap();
            let context = serde_json::from_str(&args[4]).unwrap();
            emit(
                plyresults::tournament::parse_tournament_team_pairings_with_boards(
                    &team,
                    &boards,
                    &context,
                    &ParseLimits::default(),
                ),
            );
        }
        #[cfg(feature = "room-json")]
        "catalogue" => {
            let mut bytes = Vec::new();
            io::stdin().read_to_end(&mut bytes).unwrap();
            let limits = args
                .get(2)
                .map(|s| serde_json::from_str(s).unwrap())
                .unwrap_or_default();
            emit(plyresults::catalogue::classify_chesscom_catalogue_json(
                &bytes, &limits,
            ));
        }
        #[cfg(feature = "room-json")]
        "room_tables" => {
            let bytes = fs::read(&args[2]).unwrap();
            emit(plyresults::room::derive_chesscom_room_json(
                &bytes,
                &plyresults::room::RoomLimits::default(),
            ));
        }
        #[cfg(feature = "room-json")]
        "canonical_room" => {
            let bytes = fs::read(&args[2]).unwrap();
            let context = serde_json::from_str(&args[3]).unwrap();
            emit(plyresults::tournament::parse_experimental_chesscom_room(
                &bytes,
                &context,
                &plyresults::room::RoomLimits::default(),
            ));
        }
        "default_limits" => emit(Ok(ParseLimits::default())),
        "read_sheet" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(read_xlsx_sheet_with_limits(&bytes, &limits));
        }
        "standings" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_standings_with_limits(&bytes, &limits));
        }
        "starting_list" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_starting_list_with_limits(&bytes, &limits));
        }
        "team_pairings" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_team_pairings_with_limits(&bytes, &limits));
        }
        "board_pairings" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_board_pairings_with_limits(&bytes, &limits));
        }
        "individual_pairings" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_individual_pairings_with_limits(&bytes, &limits));
        }
        "round_schedule" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_round_schedule_with_limits(&bytes, &limits));
        }
        "player_history" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_player_history_with_limits(&bytes, &limits));
        }
        "auto" => {
            let bytes = fs::read(&args[2]).unwrap();
            let limits = parse_limits(args.get(3).map(String::as_str));
            emit(parse_xlsx_auto_with_limits(&bytes, &limits));
        }
        "as" => {
            let bytes = fs::read(&args[2]).unwrap();
            let kind = match args[3].as_str() {
                "standings" => TableKind::Standings,
                "starting_list" => TableKind::StartingList,
                "team_pairings" => TableKind::TeamPairings,
                "board_pairings" => TableKind::BoardPairings,
                "individual_pairings" => TableKind::IndividualPairings,
                "round_schedule" => TableKind::RoundSchedule,
                "player_history" => TableKind::PlayerHistory,
                other => panic!("unknown kind {other}"),
            };
            let limits = parse_limits(args.get(4).map(String::as_str));
            emit(parse_xlsx_as_with_limits(&bytes, kind, &limits));
        }
        "merge" => {
            let team_bytes = fs::read(&args[2]).unwrap();
            let board_bytes = fs::read(&args[3]).unwrap();
            let mut pairings: PairingsTable =
                parse_xlsx_team_pairings_with_limits(&team_bytes, &ParseLimits::default()).unwrap();
            let boards =
                parse_xlsx_board_pairings_with_limits(&board_bytes, &ParseLimits::default())
                    .unwrap();
            let report = merge_pairings_with_boards(&mut pairings, &boards);
            #[derive(Serialize)]
            struct Out {
                table: PairingsTable,
                report: plyresults::MergeReport,
                team_schedule: plyresults::CompetitorSchedule,
                player_schedule: plyresults::CompetitorSchedule,
                round_schedule: plyresults::RoundScheduleTable,
            }
            let team_schedule = derive_team_schedule(&pairings, &args[4]);
            let player_schedule = derive_player_schedule_from_team_pairings(&pairings, &args[5]);
            let round_schedule = derive_round_schedule_from_pairings(&pairings);
            emit(Ok(Out {
                table: pairings,
                report,
                team_schedule,
                player_schedule,
                round_schedule,
            }));
        }
        "indiv_schedule" => {
            let bytes = fs::read(&args[2]).unwrap();
            let table = parse_xlsx_individual_pairings_with_limits(&bytes, &ParseLimits::default())
                .unwrap();
            emit(Ok(derive_player_schedule_from_individual_pairings(
                &table, &args[3],
            )));
        }
        "classify_export" => {
            let content_type = &args[2];
            let mut buf = Vec::new();
            io::stdin().read_to_end(&mut buf).unwrap();
            emit(classify_export_response(content_type, &buf).map(|()| true));
        }
        "parse_url" => emit(parse_chess_results_url(&args[2])),
        "build_url" => {
            let r: ChessResultsRef = serde_json::from_str(&args[2]).unwrap();
            emit(build_chess_results_export_url(&r));
        }
        "clean_team" => emit(Ok(clean_team_name(&args[2]))),
        "allowed_host" => emit(Ok(is_allowed_chess_results_host(&args[2]))),
        other => panic!("unknown op '{other}'"),
    }
}
