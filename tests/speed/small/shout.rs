fn shout(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_lowercase() {
            out.push(char::from_u32(c as u32 - 32).unwrap());
        } else {
            out.push(c);
        }
    }
    out
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog, ".repeat(100_000);
    let mut total = 0;
    for _ in 0..5 {
        total += shout(&text).matches('O').count();
    }
    println!("{total}");
}
