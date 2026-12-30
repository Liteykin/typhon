fn dot(a: &[f64], b: &[f64]) -> f64 {
    assert!(a.len() == b.len());
    let mut total = 0.0;
    for i in 0..a.len() {
        total += a[i] * b[i];
    }
    total
}

fn run(size: usize, rounds: i64) -> f64 {
    let mut a: Vec<f64> = (0..size).map(|i| i as f64).collect();
    let b: Vec<f64> = (0..size).map(|i| (size - i) as f64).collect();
    let mut total = 0.0;
    for _ in 0..rounds {
        total += dot(&a, &b);
        a[0] += 1.0;
    }
    total
}

fn main() {
    println!("{:?}", run(10_000, 5_000));
}
