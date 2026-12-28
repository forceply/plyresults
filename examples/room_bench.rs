//! Reproducible synthetic room benchmark. No provider access or private inputs.
use plyresults::room::{ChessComRoom, RoomLimits, derive_chesscom_room, derive_chesscom_room_core};
use serde_json::{Value, json};
use std::{hint::black_box, time::Instant};

fn corpus(n: usize, rounds: usize) -> Value {
    let players: Vec<_> = (0..n).map(|i| json!({"username":format!("u{i}"),"name":format!("Participant {i:05}"),"rating":1200+i%1400})).collect();
    let round_rows: Vec<_> = (0..rounds)
        .map(|r| json!({"id":format!("r{r}"),"name":format!("Round {}",r+1),"finished":true}))
        .collect();
    let mut games = Vec::with_capacity(n * rounds / 2);
    for r in 0..rounds {
        for k in 0..n / 2 {
            let a = (2 * k + r) % n;
            let b = (a + 1) % n;
            games.push(json!({"id":format!("{r}:{k}"),"board":k+1,"roundId":format!("r{r}"),"white":{"username":players[a]["username"],"name":players[a]["name"]},"black":{"username":players[b]["username"],"name":players[b]["name"]},"result":(["1-0","0-1","½-½"][(k+r)%3])}));
        }
    }
    json!({"name":"Synthetic equivalence","eventType":"swiss","complete":true,"players":players,"rounds":round_rows,"games":games})
}
fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples[samples.len() / 2]
}
fn main() {
    for n in [64, 512, 2500] {
        let room: ChessComRoom =
            serde_json::from_value(corpus(n, if n <= 64 { 8 } else { 10 })).unwrap();
        let limits = RoomLimits::default();
        let lean = derive_chesscom_room_core(&room, &limits).unwrap();
        let full = derive_chesscom_room(&room, &limits).unwrap();
        assert_eq!(lean.standings, full.standings);
        assert_eq!(lean.pairings, full.pairings);
        assert_eq!(lean.standings.rows.len(), n);
        let iterations = if n > 1024 { 7 } else { 25 };
        let mut lean_times = Vec::with_capacity(iterations);
        let mut full_times = Vec::with_capacity(iterations);
        for i in 0..iterations + 3 {
            let t = Instant::now();
            black_box(derive_chesscom_room_core(black_box(&room), &limits).unwrap());
            if i >= 3 {
                lean_times.push(t.elapsed().as_secs_f64() * 1000.);
            }
            let t = Instant::now();
            black_box(derive_chesscom_room(black_box(&room), &limits).unwrap());
            if i >= 3 {
                full_times.push(t.elapsed().as_secs_f64() * 1000.);
            }
        }
        println!(
            "{}",
            json!({"players":n,"games":room.games.len(),"iterations":iterations,"lean_median_ms":median(lean_times),"full_median_ms":median(full_times),"projection_parity":true})
        );
    }
}
