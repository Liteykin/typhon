fn vowels(text: &str) -> i64 {
    let mut count = 0;
    for c in text.chars() {
        if "aeiou".contains(c) {
            count += 1;
        }
    }
    count
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog, ".repeat(100_000);
    println!("{}", (0..20).map(|_| vowels(&text)).sum::<i64>());
}
