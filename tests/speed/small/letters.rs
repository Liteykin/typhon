fn is_same_backwards(text: &str) -> bool {
    let text = text.as_bytes();
    let (mut start, mut stop) = (0, text.len() - 1);
    while start < stop {
        if text[start] != text[stop] {
            return false;
        }
        start += 1;
        stop -= 1;
    }
    true
}

fn main() {
    let words: Vec<String> = (0..50_000i64).map(|i| (i * 7919 % 100_003).to_string()).collect();
    let mut count = 0;
    for _ in 0..10 {
        for word in &words {
            let both = word.clone() + &word.chars().rev().collect::<String>();
            if is_same_backwards(&both) {
                count += 1;
            }
            if *word == word.chars().rev().collect::<String>() {
                count += 1;
            }
            if word.starts_with("12") || word.ends_with("34") || word.contains("99") {
                count += word.replace('9', "nine").chars().count();
            }
        }
    }
    println!("{count}");
}
