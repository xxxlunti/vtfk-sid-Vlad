// ЛР5, рівень 3: порівняння старої та нової decode_all
// запуск: cargo run --release --example bench_decode
use std::time::Instant;

use sidkit::logscan::{decode_all, decode_all_old};

fn main() {
    let count = 50_000;
    let fragments: Vec<String> = (0..count)
        .map(|i| format!("sector-a4-hotel-line-{i:05}-level-minus3"))
        .collect();

    let runs = 20;

    let start = Instant::now();
    let mut total_old = 0;
    for _ in 0..runs {
        total_old += decode_all_old(fragments.clone()).len();
    }
    let old_time = start.elapsed() / runs;

    let start = Instant::now();
    let mut total_new = 0;
    for _ in 0..runs {
        total_new += decode_all(&fragments).len();
    }
    let new_time = start.elapsed() / runs;

    println!("рядків: {count}, повторів: {runs}");
    println!("до   (з .clone()): {:?} на прохід ({total_old})", old_time);
    println!("після (позичання): {:?} на прохід ({total_new})", new_time);
}
