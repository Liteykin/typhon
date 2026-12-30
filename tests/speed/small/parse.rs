fn total_of(text: &str) -> i64 {
    let mut total = 0;
    for part in text.split(',') {
        total += part.parse::<i64>().unwrap();
    }
    total
}

fn main() {
    let text = (0..500_000i64).map(|i| (i * 7919 % 1_000_003).to_string()).collect::<Vec<_>>().join(",");
    println!("{}", (0..5).map(|_| total_of(&text)).sum::<i64>());
}
