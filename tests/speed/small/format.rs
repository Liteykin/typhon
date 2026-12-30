fn line(number: i64, value: f64) -> String {
    format!("{number:>8}: {value:.2} ({number:x})")
}

fn main() {
    let mut total = 0;
    for i in 0..1_000_000i64 {
        total += line(i, i as f64 * 1.5).len();
    }
    println!("{total}");
}
