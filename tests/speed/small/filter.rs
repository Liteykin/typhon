fn run(size: i64, rounds: i64) -> i64 {
    let xs: Vec<i64> = (0..size).map(|i| i * 7 % 1000).collect();
    let mut total = 0;
    for limit in 0..rounds {
        let small: Vec<i64> = xs.iter().filter(|&&x| x < limit).map(|x| x * 2).collect();
        total += small.len() as i64 + small.last().copied().unwrap_or(0);
    }
    total
}

fn main() {
    println!("{}", run(100_000, 300));
}
