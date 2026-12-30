fn search(xs: &[i64], x: i64) -> usize {
    let (mut low, mut high) = (0, xs.len());
    while low < high {
        let middle = (low + high) / 2;
        if xs[middle] < x {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

fn run(size: i64, rounds: i64) -> i64 {
    let xs: Vec<i64> = (0..size).map(|i| 3 * i).collect();
    let mut total = 0;
    for i in 0..rounds {
        total += search(&xs, i * 7 % (3 * size)) as i64;
    }
    total
}

fn main() {
    println!("{}", run(100_000, 3_000_000));
}
