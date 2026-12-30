fn total(xs: &[i64]) -> i64 {
    let mut result = 0;
    for x in xs {
        result += x;
    }
    result
}

fn run(size: usize, rounds: usize) -> i64 {
    let mut xs: Vec<i64> = (0..size).map(|i| (i % 100) as i64).collect();
    let mut result = 0;
    for i in 0..rounds {
        xs[i % size] += 1;
        result += total(&xs);
    }
    result
}

fn main() {
    println!("{}", run(10_000, 10_000));
}
