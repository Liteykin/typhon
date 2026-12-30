#[derive(Default)]
struct Sums {
    plain: f64,
    weighted: f64,
}

fn best(rows: &[Vec<f64>], weights: &[f64]) -> f64 {
    let mut most = 0.0_f64;
    for row in rows {
        let (mut own, mut others) = (Sums::default(), Sums::default());
        for (value, weight) in row.iter().zip(weights) {
            own.plain += value;
            own.weighted += value * weight;
            others.plain += weight;
            others.weighted += own.plain * 0.5;
        }
        most = most.max(own.plain + own.weighted + others.plain + others.weighted);
    }
    most
}

fn main() {
    let weights: Vec<f64> = (0..200).map(|i| i as f64 * 0.25).collect();
    let rows: Vec<Vec<f64>> = (0..100).map(|j| (0..200).map(|i| (i * j % 7) as f64 * 0.5).collect()).collect();
    let mut total = 0.0;
    for _ in 0..300 {
        total += best(&rows, &weights);
    }
    println!("{total:?}");
}
