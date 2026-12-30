fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn total(limit: i64) -> i64 {
    let mut result = 0;
    for a in 1..limit {
        for b in 1..a {
            result += gcd(a, b);
        }
    }
    result
}

fn main() {
    println!("{}", total(1500));
}
