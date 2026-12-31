//! Matched typed input/output, public independent synthetic rooms only.
//! Partial-vs-strict plus observed ownership is measured only for unchanged
//! valid inputs; non-equivalent conflicted cases are never speed comparisons.
use serde_json::{Value, json};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
    time::Instant,
};
struct Meter;
static TRACK: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if TRACK.load(Relaxed) && !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size(), Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let p = unsafe { System.realloc(p, l, n) };
        if TRACK.load(Relaxed) && !p.is_null() {
            COUNT.fetch_add(1, Relaxed);
            BYTES.fetch_add(n, Relaxed);
        }
        p
    }
}
#[global_allocator]
static ALLOC: Meter = Meter;
fn measure(f: impl FnOnce()) -> [usize; 2] {
    COUNT.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    TRACK.store(true, Relaxed);
    f();
    TRACK.store(false, Relaxed);
    [COUNT.load(Relaxed), BYTES.load(Relaxed)]
}
fn make_room(n: usize, rounds: usize, team: bool) -> Value {
    let total = if team { n * 4 } else { n };
    let players = (0..total)
        .map(|i| {
            json!({"username":format!("u{i}"),"name":format!("Player {i}"),"rating":1800+i%600,
        "team":team.then(||format!("Team {}",i/4))})
        })
        .collect::<Vec<_>>();
    let rr=(0..rounds).map(|r|json!({"id":format!("r{r}"),"name":format!("Round {}",r+1),"roundNumber":r+1,"finished":true})).collect::<Vec<_>>();
    let mut games = vec![];
    for r in 0..rounds {
        for m in 0..n / 2 {
            let a = (m * 2 + r) % n;
            let b = (a + 1) % n;
            for board in 0..if team { 4 } else { 1 } {
                let (w, k) = if team {
                    if board % 2 == 0 {
                        (a * 4 + board, b * 4 + board)
                    } else {
                        (b * 4 + board, a * 4 + board)
                    }
                } else {
                    (a, b)
                };
                games.push(
                    json!({"id":format!("g{r}-{m}-{board}"),"roundId":format!("r{r}"),
                    "board":if team{board+1}else{m+1},"table":team.then_some(m+1),
                    "white":{"username":format!("u{w}")},"black":{"username":format!("u{k}")},
                    "result":(["1-0","0-1","½-½"][(r+m+board)%3])}),
                );
            }
        }
    }
    json!({"name":"Synthetic room","eventType":if team {"team-swiss"}else{"swiss"},"complete":true,"expectedBoards":team.then_some(4),"players":players,"rounds":rr,"games":games})
}
fn pct(xs: &[f64], p: f64) -> f64 {
    let mut s = xs.to_vec();
    s.sort_by(f64::total_cmp);
    s[((s.len() - 1) as f64 * p).ceil() as usize]
}
// The old individual match_points field duplicated game_points. That is
// an intentional semantic correction, not a timing-equivalence trick.
fn normalize_old_core(mut v: Value, team: bool) -> Value {
    if !team {
        let table = &mut v["standings"];
        for r in table["rows"].as_array_mut().unwrap() {
            assert_eq!(
                r["match_points"], r["game_points"],
                "legacy duplicate points"
            );
            r["match_points"] = Value::Null;
        }
        table["match_points_meaning"] = Value::Null;
        let wins = table["columns"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|c| c["key"] == "wins")
            .unwrap();
        assert_eq!(wins["meaning"], "Observed wins");
        wins["meaning"] = json!("Observed played wins, excluding non-played awards");
    }
    v
}
fn main() {
    for (label, n, r, team) in [
        ("swiss64", 64, 8, false),
        ("swiss512", 512, 10, false),
        ("swiss2500", 2500, 10, false),
        ("team128", 128, 12, true),
    ] {
        let bytes = serde_json::to_vec(&make_room(n, r, team)).unwrap();
        let old = published::room::parse_room_json(&bytes, &Default::default()).unwrap();
        let new = candidate::room::parse_room_json(&bytes, &Default::default()).unwrap();
        let a = published::room::derive_chesscom_room_core(&old, &Default::default()).unwrap();
        let b = candidate::room::derive_chesscom_room_core(&new, &Default::default()).unwrap();
        let c = candidate::room::derive_partial_chesscom_room(new.clone(), &Default::default())
            .unwrap();
        let old_partial =
            published::room::derive_partial_chesscom_room(old.clone(), &Default::default())
                .unwrap();
        assert_eq!(
            normalize_old_core(serde_json::to_value(&a).unwrap(), team),
            serde_json::to_value(&b).unwrap()
        );
        assert_eq!(b, c.tables);
        let mut old_p = serde_json::to_value(&old_partial).unwrap();
        old_p["tables"] = normalize_old_core(old_p["tables"].take(), team);
        assert_eq!(old_p, serde_json::to_value(&c).unwrap());
        assert_eq!(new, c.observed);
        assert_eq!(c.accepted_occurrences, new.games.len());
        assert!(c.quarantined.is_empty());
        let repeats = if n > 1000 {
            1
        } else if n > 100 {
            4
        } else {
            24
        };
        // Strict mode is measured with borrowed input; source-retention mode
        // accounts for ownership and returning source on both sides.
        for owned in [false, true] {
            let run = |arm: usize| {
                if arm < 2 {
                    if owned {
                        black_box(
                            published::room::derive_partial_chesscom_room(
                                black_box(old.clone()),
                                &Default::default(),
                            )
                            .unwrap(),
                        );
                    } else {
                        black_box(
                            published::room::derive_chesscom_room_core(
                                black_box(&old),
                                &Default::default(),
                            )
                            .unwrap(),
                        );
                    }
                } else if owned {
                    black_box(
                        candidate::room::derive_partial_chesscom_room(
                            black_box(new.clone()),
                            &Default::default(),
                        )
                        .unwrap(),
                    );
                } else {
                    black_box(
                        candidate::room::derive_chesscom_room_core(
                            black_box(&new),
                            &Default::default(),
                        )
                        .unwrap(),
                    );
                }
            };
            let alloc = [measure(|| run(0)), measure(|| run(2))];
            let mut raw = [vec![], vec![], vec![]];
            for a in 0..3 {
                run(a);
            }
            for i in 0..21 {
                for j in 0..3 {
                    let a = (i + j) % 3;
                    let t = Instant::now();
                    for _ in 0..repeats {
                        run(a);
                    }
                    raw[a].push(t.elapsed().as_secs_f64() * 1000. / repeats as f64);
                }
            }
            println!(
                "{}",
                json!({"shape":label,"games":new.games.len(),"mode":if owned{"valid_observation_source_retained"}else{"strict_borrowed"},"common_tables_exact":true,"baseline":"published 0.2.1","common_partial_exact":true,"intentional_difference":if team{"none"}else{"individual match_points no longer duplicates game_points; wins label clarifies played wins (identical all-played synthetic output values)"},"blocks":21,"repeats":repeats,"p50_ms_published_AA_candidate":raw.each_ref().map(|x|pct(x,0.5)),"p95_ms_published_AA_candidate":raw.each_ref().map(|x|pct(x,0.95)),"allocation_count_bytes_published_candidate":alloc,"raw_ms":raw})
            );
        }
    }
}
