use std::{hint::black_box,time::Instant};
use serde_json::json;
fn p(xs:&[f64], q:f64)->f64{let mut x=xs.to_vec();x.sort_by(f64::total_cmp);x[((x.len()-1)as f64*q).ceil()as usize]}
fn main(){
 let path=std::env::args().nth(1).unwrap();let bytes=std::fs::read(path).unwrap();
 for decode in [true,false]{
  if decode {assert_eq!(published::read_xlsx_sheet(&bytes).unwrap(),candidate::read_xlsx_sheet(&bytes).unwrap());}
  else{assert_eq!(serde_json::to_value(published::parse_xlsx_standings(&bytes).unwrap()).unwrap(),serde_json::to_value(candidate::parse_xlsx_standings(&bytes).unwrap()).unwrap());}
  let run=|arm:usize|{
    if decode {if arm==2{black_box(candidate::read_xlsx_sheet(black_box(&bytes)).unwrap());}else{black_box(published::read_xlsx_sheet(black_box(&bytes)).unwrap());}}
    else if arm==2{black_box(candidate::parse_xlsx_standings(black_box(&bytes)).unwrap());}else{black_box(published::parse_xlsx_standings(black_box(&bytes)).unwrap());}
  };
  let mut raw=[vec![],vec![],vec![]];
  for i in 0..3{for _ in 0..20{run(i);}}
  for block in 0..63{for j in 0..3{let a=(block+j)%3;let t=Instant::now();for _ in 0..30 {run(a);}raw[a].push(t.elapsed().as_secs_f64()*1000./30.);}}
  println!("{}",json!({"op":if decode{"decode"}else{"standings"},"blocks":63,"iterations":30,"exact_output":true,"p50_ms":raw.each_ref().map(|x|p(x,0.5)),"p95_ms":raw.each_ref().map(|x|p(x,0.95)),"raw_ms":raw}));
 }
}
