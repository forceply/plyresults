use calamine::{Reader, Xlsx};
use serde_json::{Value, json};
use std::{
    env, fs,
    hint::black_box,
    io::Cursor,
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    time::Instant,
};
// Instrumentation belongs only to this isolated executable, not the published library.
#[cfg(feature = "instrument-alloc")]
use std::alloc::{GlobalAlloc, Layout, System};
#[cfg(feature = "instrument-alloc")]
struct Counting;
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
// SAFETY: forward exactly the allocator's layout/ptr contracts to System.
#[cfg(feature = "instrument-alloc")]
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size() as u64, Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(n as u64, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[cfg(feature = "instrument-alloc")]
#[global_allocator]
static ALLOC: Counting = Counting;
fn peak_rss_kib() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|s| {
            s.strip_prefix("VmHWM:")
                .and_then(|v| v.split_whitespace().next()?.parse().ok())
        })
}

fn run(op: &str, bytes: &[u8]) -> Value {
    match op {
        "standings" => json!(plyresults::parse_xlsx_standings(bytes).unwrap()),
        "starting_list" => json!(plyresults::parse_xlsx_starting_list(bytes).unwrap()),
        "individual_pairings" => json!(plyresults::parse_xlsx_individual_pairings(bytes).unwrap()),
        "decode" => json!(plyresults::read_xlsx_sheet(bytes).unwrap()),
        "calamine" => {
            let mut book = Xlsx::new(Cursor::new(bytes)).unwrap();
            let range = book.worksheet_range_at(0).unwrap().unwrap();
            let rows: Vec<Vec<String>> = range
                .rows()
                .map(|row| {
                    row.iter()
                        .map(|cell| cell.to_string().trim().to_owned())
                        .collect()
                })
                .collect();
            json!(rows)
        }
        _ => panic!("unsupported operation"),
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let op = &args[1];
    let bytes = fs::read(&args[2]).expect("input read");
    let reps: usize = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(1);
    assert!((1..=100).contains(&reps));
    black_box(run(op, &bytes));
    black_box(run(op, &bytes));
    let mut timings = Vec::with_capacity(reps);
    let mut allocations = Vec::with_capacity(reps);
    let mut value = Value::Null;
    for _ in 0..reps {
        let before_calls = CALLS.load(Relaxed);
        let before_bytes = BYTES.load(Relaxed);
        let t = Instant::now();
        value = black_box(run(op, black_box(&bytes)));
        timings.push(t.elapsed().as_nanos() as u64);
        allocations.push([
            CALLS.load(Relaxed) - before_calls,
            BYTES.load(Relaxed) - before_bytes,
        ]);
    }
    println!(
        "{}",
        json!({"value":value,"timings_ns":timings,"allocation_calls_and_requested_bytes":if cfg!(feature="instrument-alloc") {Some(allocations)} else {None},"peak_rss_kib":peak_rss_kib()})
    );
}
