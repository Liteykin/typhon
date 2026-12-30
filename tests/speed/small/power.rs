fn power(mut base: i64, mut exponent: i64, modulus: i64) -> i64 {
    let mut result = 1;
    base = base.rem_euclid(modulus);
    while exponent > 0 {
        if exponent % 2 == 1 {
            result = result * base % modulus;
        }
        base = base * base % modulus;
        exponent /= 2;
    }
    result
}

fn total(limit: i64) -> i64 {
    let mut result = 0;
    for n in 0..limit {
        result ^= power(n, 1_000_000_005, 1_000_000_007);
    }
    result
}

fn main() {
    println!("{}", total(150_000));
}
