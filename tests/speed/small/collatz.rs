fn steps(mut n: i64) -> i64 {
    let mut count = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        count += 1;
    }
    count
}

fn longest(limit: i64) -> i64 {
    let (mut best, mut place) = (0, 0);
    for n in 1..limit {
        let count = steps(n);
        if count > best {
            (best, place) = (count, n);
        }
    }
    place
}

fn main() {
    println!("{}", longest(300_000));
}
