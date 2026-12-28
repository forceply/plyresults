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
        let _ = LIVE.fetch_update(Relaxed, Relaxed, |v| Some(v.saturating_sub(size)));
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
                            retain_provider_details: lane == 2,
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
    pub fn run() {
        let args: Vec<_> = std::env::args().collect();
        let room = args[1] == "room";
        let bytes = std::fs::read(&args[2]).unwrap();
        let iters: usize = args.get(3).map_or(21, |n| n.parse().unwrap());
        assert!(iters > 2);
        let mut times: [Vec<f64>; 3] = Default::default();
        for i in 0..3 {
            for lane in 0..3 {
                drop(black_box(execute(&bytes, room, (i + lane) % 3)));
            }
        }
        for i in 0..iters {
            for j in 0..3 {
                let lane = (i + j) % 3;
                let start = Instant::now();
                let out = execute(black_box(&bytes), room, lane);
                black_box(&out);
                times[lane].push(start.elapsed().as_secs_f64() * 1000.);
                drop(out);
            }
        }
        let mut reports = vec![];
        for lane in 0..3 {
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
                lane: ["legacy", "canonical_lean", "canonical_rich"][lane],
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
                assert_eq!(a.observed_games, b.observed_games);
                for (a, b) in a.views.iter().zip(&b.views) {
                    assert_eq!(a.view, b.view);
                }
            }
            _ => unreachable!(),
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
