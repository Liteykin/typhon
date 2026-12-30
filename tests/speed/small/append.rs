fn run(size: i64, rounds: i64) -> i64 {
    let mut total = 0;
    for i in 0..rounds {
        let mut xs: Vec<i64> = vec![];
        for x in 0..size {
            xs.push(x ^ i);
        }
        total += xs[xs.len() - 1] + xs.len() as i64;
    }
    total
}

fn main() {
    println!("{}", run(1_000, 50_000));
}
