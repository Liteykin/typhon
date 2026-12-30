fn root(n: f64) -> f64 {
    let mut guess = n;
    for _ in 0..30 {
        guess = 0.5 * (guess + n / guess);
    }
    guess
}

fn total(limit: i64) -> f64 {
    let mut result = 0.0;
    for n in 1..limit {
        result += root(n as f64);
    }
    result
}

fn main() {
    println!("{}", total(400_000));
}
