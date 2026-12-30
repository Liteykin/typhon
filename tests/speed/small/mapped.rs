fn run(xs: &[i64], limit: i64) -> i64 {
    let small: Vec<i64> = xs.iter().copied().filter(|x| x % 1000 < limit).collect();
    let squares: Vec<i64> = small.iter().map(|x| x * x % 997).collect();
    let mut best = squares[0];
    for &x in &squares {
        if x ^ 341 > best ^ 341 {
            best = x;
        }
    }
    squares.iter().map(|x| x + best).sum::<i64>() + small.len() as i64
}

fn main() {
    let xs: Vec<i64> = (0..100_000).map(|i| i * 7919 % 100_003).collect();
    println!("{}", (1..200).map(|n| run(&xs, n * 5)).sum::<i64>());
}
