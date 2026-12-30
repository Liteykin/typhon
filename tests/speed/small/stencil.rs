fn smooth(a: &[f64], b: &mut [f64]) {
    assert!(a.len() == b.len());
    for i in 1..a.len() - 1 {
        b[i] = (a[i - 1] + a[i] + a[i + 1]) / 3.0;
    }
}

fn run(size: usize, rounds: i64) -> f64 {
    let mut a: Vec<f64> = (0..size).map(|i| (i % 10) as f64).collect();
    let mut b = a.clone();
    for _ in 0..rounds {
        smooth(&a, &mut b);
        smooth(&b, &mut a);
    }
    a[size / 2]
}

fn main() {
    println!("{:?}", run(10_000, 3_000));
}
