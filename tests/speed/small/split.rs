fn longest(text: &str) -> usize {
    let mut best = 0;
    for word in text.split_whitespace() {
        let size = word.chars().count();
        if size > best {
            best = size;
        }
    }
    best
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog, ".repeat(50_000);
    let mut total = 0;
    for _ in 0..10 {
        total += longest(&text) + text.split(' ').collect::<Vec<_>>().join("-").len();
    }
    println!("{total}");
}
