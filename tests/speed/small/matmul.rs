fn matrix(size: usize, seed: f64) -> Vec<Vec<f64>> {
    (0..size).map(|row| (0..size).map(|column| seed + (row * column) as f64).collect()).collect()
}

fn multiply(a: &[Vec<f64>], b: &[Vec<f64>], size: usize) -> Vec<Vec<f64>> {
    let mut result = vec![vec![0.0; size]; size];
    for i in 0..size {
        let (row, out) = (&a[i], &mut result[i]);
        for j in 0..size {
            let (x, other) = (row[j], &b[j]);
            for k in 0..size {
                out[k] += x * other[k];
            }
        }
    }
    result
}

fn trace(m: &[Vec<f64>]) -> f64 {
    let mut total = 0.0;
    for i in 0..m.len() {
        total += m[i][i];
    }
    total
}

fn main() {
    println!("{:?}", trace(&multiply(&matrix(300, 1.5), &matrix(300, 2.5), 300)));
}
