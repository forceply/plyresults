//! Separate allocation/timing experiment; never part of production library.
#[cfg(feature = "room-json")]
mod bench {
    use plyresults::{
        ParseLimits, ParsedSheet,
        room::{DerivedRoomTables, RoomLimits, derive_chesscom_room_json},
        tournament::*,
    };
    use serde::Serialize;
    use std::{
        alloc::{GlobalAlloc, Layout, System},
        hint::black_box,
        sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        time::Instant,
    };
    struct Meter;
    static TRACK: AtomicBool = AtomicBool::new(false);
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static REQUEST: AtomicUsize = AtomicUsize::new(0);
    static LIVE: AtomicUsize = AtomicUsize::new(0);
    static PEAK: AtomicUsize = AtomicUsize::new(0);
    fn add(size: usize) {
        CALLS.fetch_add(1, Relaxed);
        REQUEST.fetch_add(size, Relaxed);
        let now = LIVE.fetch_add(size, Relaxed) + size;
        PEAK.fetch_max(now, Relaxed);
    }
    fn remove(size: usize) {
        let mut old = LIVE.load(Relaxed);
        loop {
            match LIVE.compare_exchange_weak(old, old.saturating_sub(size), Relaxed, Relaxed) {
                Ok(_) => break,
                Err(current) => old = current,
            }
        }
    }
    // SAFETY: forwarded layout/pointer and allocator semantics unchanged, counters only.
    unsafe impl GlobalAlloc for Meter {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let p = unsafe { System.alloc(l) };
            if !p.is_null() && TRACK.load(Relaxed) {
                add(l.size());
            }
            p
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            if TRACK.load(Relaxed) {
                remove(l.size());
            }
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            let q = unsafe { System.realloc(p, l, n) };
            if !q.is_null() && TRACK.load(Relaxed) {
                remove(l.size());
                add(n);
            }
            q
        }
    }
    #[global_allocator]
    static ALLOC: Meter = Meter;
    #[derive(Serialize)]
    #[serde(untagged)]
    #[allow(clippy::large_enum_variant)] // stack-only measurement: do not add a benchmark-induced Box allocation
    enum Output {
        Legacy(ParsedSheet),
        Room(DerivedRoomTables),
        Canonical(TournamentSnapshot),
        CanonicalRoom(ExperimentalRoomSnapshot),
    }
    fn execute(bytes: &[u8], room: bool, lane: usize) -> Output {
        if room {
            if lane == 0 {
                Output::Room(derive_chesscom_room_json(bytes, &RoomLimits::default()).unwrap())
            } else {
                Output::CanonicalRoom(
                    parse_experimental_chesscom_room(
                        bytes,
                        &ExperimentalRoomContext {
                            retain_provider_details: lane == 4,
                            include_observations: matches!(lane, 2 | 4),
                            requested_views: (lane == 3).then(|| vec![RoomViewKind::Standings]),
                            ..Default::default()
                        },
                        &RoomLimits::default(),
                    )
                    .unwrap(),
                )
            }
        } else if lane == 0 {
            Output::Legacy(plyresults::parse_xlsx_auto(bytes).unwrap())
        } else {
            Output::Canonical(
                parse_tournament_xlsx(
                    bytes,
                    None,
                    &ChessResultsContext {
                        retain_provider_details: lane == 2,
                        ..Default::default()
                    },
                    &ParseLimits::default(),
                )
                .unwrap(),
            )
        }
    }
    #[derive(Serialize)]
    struct Receipt {
        lane: &'static str,
        raw_ms: Vec<f64>,
        p50_ms: f64,
        p95_ms: f64,
        alloc_realloc: usize,
        requested_bytes: usize,
        peak_live_bytes: usize,
        retained_bytes: usize,
        json_bytes: usize,
    }
    fn catalogue_bench(iters: usize) {
        use plyresults::catalogue::{
            CatalogueKind, CatalogueLimits, classify_chesscom_catalogue_json,
        };
        use serde_json::json;
        assert!((21..=1001).contains(&iters));
        let room = json!({"slug":"synthetic-room","name":"Synthetic room","eventType":"team-match","status":"scheduled","startTime":1750000000000i64});
        let large_games=(0..25_000).map(|i|json!({"id":i+1,"roundId":i/100+1,"white":{"id":i%5000+1,"name":"Synthetic player"},"black":{"id":(i+1)%5000+1,"name":"Synthetic player"},"opaque":"ignored payload"})).collect::<Vec<_>>();
        let large_players = (0..5000)
            .map(|i| json!({"id":i+1,"name":"Synthetic player","opaque":"ignored payload"}))
            .collect::<Vec<_>>();
        let index = |n: usize| json!({"index":{"slug":"synthetic-index","name":"Synthetic index"},"rooms":(0..n).map(|i|json!({"id":i+100,"slug":format!("child-{i:03}"),"name":format!("Child {i}"),"eventType":if i%2==0{"swiss"}else{"team-match"},"startTime":1750000000000i64+i as i64*86400000})).collect::<Vec<_>>()});
        let inputs = [
            (
                "room_metadata",
                serde_json::to_vec(&json!({"room":room,"games":[],"players":[],"rounds":[]}))
                    .unwrap(),
            ),
            (
                "room_ignored_25k_games_5k_players",
                serde_json::to_vec(
                    &json!({"room":room,"games":large_games,"players":large_players,"rounds":[]}),
                )
                .unwrap(),
            ),
            ("index_13", serde_json::to_vec(&index(13)).unwrap()),
            ("index_256", serde_json::to_vec(&index(256)).unwrap()),
            ("flat_room_ignored_25k_games_5k_players",serde_json::to_vec(&json!({"type":"room","slug":"synthetic-room","name":"Synthetic room","eventType":"team-match","status":"scheduled","startTime":1750000000000i64,"games":large_games,"players":large_players,"rounds":[]})).unwrap()),
        ];
        let limits = CatalogueLimits::default();
        let classify = |bytes: &[u8]| {
            classify_chesscom_catalogue_json(bytes, &limits).expect("valid synthetic catalogue")
        };
        let expected = inputs.iter().map(|(_, b)| classify(b)).collect::<Vec<_>>();
        assert_eq!(expected[0], expected[1]);
        assert_eq!(expected[0].kind, CatalogueKind::Room);
        assert_eq!(expected[4].kind, CatalogueKind::Room);
        assert_eq!(
            expected[4].scope,
            plyresults::catalogue::CatalogueScope::Unspecified
        );
        let mut flat_identity = expected[4].identity.clone().unwrap();
        assert_eq!(flat_identity.source_type.as_deref(), Some("room"));
        flat_identity.source_type = None;
        assert_eq!(Some(&flat_identity), expected[0].identity.as_ref());
        for (lane, count) in [(2, 13), (3, 256)] {
            assert_eq!(expected[lane].kind, CatalogueKind::Index);
            let children = expected[lane].children.as_ref().unwrap();
            assert_eq!(children.len(), count);
            for (i, child) in children.iter().enumerate() {
                assert_eq!(child.id.as_deref(), Some((i + 100).to_string().as_str()));
                assert_eq!(child.slug, format!("child-{i:03}"));
                assert_eq!(
                    child.start_time,
                    Some(1750000000000i64 + i as i64 * 86400000)
                );
            }
        }
        let mut samples = vec![Vec::with_capacity(iters); inputs.len()];
        for i in 0..(iters + 3) {
            for j in 0..inputs.len() {
                let lane = (i + j) % inputs.len();
                let start = Instant::now();
                let out = classify(black_box(&inputs[lane].1));
                black_box(&out);
                let elapsed = start.elapsed().as_secs_f64() * 1000.;
                assert_eq!(out, expected[lane]);
                if i >= 3 {
                    samples[lane].push(elapsed)
                }
            }
        }
        let mut reports = vec![];
        for (lane, (label, bytes)) in inputs.iter().enumerate() {
            CALLS.store(0, Relaxed);
            REQUEST.store(0, Relaxed);
            LIVE.store(0, Relaxed);
            PEAK.store(0, Relaxed);
            TRACK.store(true, Relaxed);
            let out = classify(bytes);
            black_box(&out);
            TRACK.store(false, Relaxed);
            assert_eq!(out, expected[lane]);
            let mut sorted = samples[lane].clone();
            sorted.sort_by(f64::total_cmp);
            reports.push(serde_json::json!({
                "lane":label,"input_bytes":bytes.len(),"raw_ms":samples[lane],
                "p50_ms":sorted[(iters-1)/2],"p95_ms":sorted[((iters as f64*0.95).ceil() as usize)-1],
                "alloc_realloc":CALLS.load(Relaxed),"requested_bytes":REQUEST.load(Relaxed),
                "peak_live_bytes":PEAK.load(Relaxed),"retained_bytes":LIVE.load(Relaxed),
                "output_bytes":serde_json::to_vec(&out).unwrap().len()
            }));
        }
        println!(
            "{}",
            serde_json::json!({"synthetic":true,"iterations":iters,
            "timed":"classification + owned output; input generation, verification and serialization excluded; rotating order; allocation tracked in separate pass; not OS RSS",
            "room_outputs_exact":true,"flat_room_identity_matches_except_explicit_type_and_scope":true,"index_identity_order_dates":true,"lanes":reports})
        );
    }
    pub fn run() {
        let args: Vec<_> = std::env::args().collect();
        if args.get(1).is_some_and(|s| s == "catalogue") {
            catalogue_bench(args.get(2).map_or(101, |n| n.parse().unwrap()));
            return;
        }
        let room = args[1] == "room";
        let bytes = std::fs::read(&args[2]).unwrap();
        let iters: usize = args.get(3).map_or(21, |n| n.parse().unwrap());
        assert!(iters > 2);
        let labels: &[_] = if room {
            &[
                "legacy",
                "canonical_default",
                "canonical_full_observations",
                "canonical_selected_standings",
                "canonical_rich",
            ]
        } else {
            &["legacy", "canonical_lean", "canonical_rich"]
        };
        let lanes = labels.len();
        // Optional one-shot full output lane for external process RSS measurement.
        if let Ok(label) = std::env::var("PLYRESULTS_SINGLE_LANE") {
            let lane = labels.iter().position(|x| *x == label).expect("known lane");
            let out = execute(&bytes, room, lane);
            let json = serde_json::to_vec(&out).unwrap();
            println!(
                "{}",
                serde_json::json!({"lane":label,"json_bytes":json.len(),"status":"ok"})
            );
            black_box(json);
            return;
        }
        let mut times = vec![Vec::<f64>::new(); lanes];
        for i in 0..3 {
            for lane in 0..lanes {
                drop(black_box(execute(&bytes, room, (i + lane) % lanes)));
            }
        }
        for i in 0..iters {
            for j in 0..lanes {
                let lane = (i + j) % lanes;
                let start = Instant::now();
                let out = execute(black_box(&bytes), room, lane);
                black_box(&out);
                times[lane].push(start.elapsed().as_secs_f64() * 1000.);
                drop(out);
            }
        }
        let mut reports = vec![];
        for lane in 0..lanes {
            CALLS.store(0, Relaxed);
            REQUEST.store(0, Relaxed);
            LIVE.store(0, Relaxed);
            PEAK.store(0, Relaxed);
            TRACK.store(true, Relaxed);
            let out = execute(&bytes, room, lane);
            black_box(&out);
            TRACK.store(false, Relaxed);
            let mut sorted = times[lane].clone();
            sorted.sort_by(f64::total_cmp);
            let r = Receipt {
                lane: labels[lane],
                raw_ms: times[lane].clone(),
                p50_ms: sorted[(iters - 1) / 2],
                p95_ms: sorted[((iters as f64 * 0.95).ceil() as usize) - 1],
                alloc_realloc: CALLS.load(Relaxed),
                requested_bytes: REQUEST.load(Relaxed),
                peak_live_bytes: PEAK.load(Relaxed),
                retained_bytes: LIVE.load(Relaxed),
                json_bytes: serde_json::to_vec(&out).unwrap().len(),
            };
            reports.push(r);
        }
        // Shared facts must match exactly; rich includes optional provider data and is not an equal-output timing claim.
        match (execute(&bytes, room, 1), execute(&bytes, room, 2)) {
            (Output::Canonical(a), Output::Canonical(b)) => assert_eq!(a.view, b.view),
            (Output::CanonicalRoom(a), Output::CanonicalRoom(b)) => {
                assert!(a.observed_games.is_none() && b.observed_games.is_some());
                for (a, b) in a.views.iter().zip(&b.views) {
                    assert_eq!(a.view, b.view);
                }
            }
            _ => unreachable!(),
        }
        if room {
            let (
                Output::CanonicalRoom(full),
                Output::CanonicalRoom(selected),
                Output::CanonicalRoom(rich),
            ) = (
                execute(&bytes, true, 2),
                execute(&bytes, true, 3),
                execute(&bytes, true, 4),
            )
            else {
                unreachable!()
            };
            assert_eq!(full.views[0], selected.views[0]);
            assert_eq!(full.observed_games, rich.observed_games);
            for (a, b) in full.views.iter().zip(&rich.views) {
                assert_eq!(a.view, b.view);
            }
        }
        println!("{}",serde_json::to_string(&serde_json::json!({"input_bytes":bytes.len(),"iterations":iters,"timed":"parse plus owned result, serialization excluded; rotated lane order; allocation measured separately","lanes":reports})).unwrap());
    }
}
#[cfg(feature = "room-json")]
fn main() {
    bench::run()
}
#[cfg(not(feature = "room-json"))]
fn main() {
    eprintln!("enable room-json")
}
