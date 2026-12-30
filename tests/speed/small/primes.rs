fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

fn count(limit: i64) -> i64 {
    (0..limit).filter(|&n| is_prime(n)).count() as i64
}

fn main() {
    println!("{}", count(300_000));
}
