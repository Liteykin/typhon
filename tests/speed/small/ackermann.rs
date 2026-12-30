fn ackermann(m: i64, n: i64) -> i64 {
    if m == 0 {
        return n + 1;
    }
    if n == 0 {
        return ackermann(m - 1, 1);
    }
    ackermann(m - 1, ackermann(m, n - 1))
}

fn main() {
    let mut total = 0;
    for n in 300..450 {
        total += ackermann(2, n);
    }
    println!("{} {}", total, ackermann(3, 6));
}
