fn harmonic(n: i64) -> f64 {
    let mut total = 0.0;
    for i in 1..=n {
        total += 1.0 / i as f64;
    }
    total
}

fn main() {
    println!("{}", harmonic(20_000_000));
}
