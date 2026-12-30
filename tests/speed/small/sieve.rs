fn sieve(limit: usize) -> i64 {
    let mut is_prime = vec![true; limit];
    let mut count = 0;
    for n in 2..limit {
        if is_prime[n] {
            count += 1;
            for multiple in (n * n..limit).step_by(n) {
                is_prime[multiple] = false;
            }
        }
    }
    count
}

fn main() {
    println!("{}", sieve(10_000_000));
}
