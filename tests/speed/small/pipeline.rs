fn numbers(limit: i64) -> impl Iterator<Item = i64> {
    0..limit
}

fn odd_squares(limit: i64) -> impl Iterator<Item = i64> {
    numbers(limit).filter(|n| n % 2 == 1).map(|n| n * n)
}

fn pairs(limit: i64) -> impl Iterator<Item = (i64, i64)> {
    let mut before = 0;
    odd_squares(limit).map(move |square| (std::mem::replace(&mut before, square), square))
}

fn total(limit: i64) -> i64 {
    pairs(limit).filter(|(_, b)| b % 3 != 0).map(|(a, b)| (b - a).rem_euclid(7)).sum()
}

fn main() {
    println!("{}", total(30_000_000));
}
