fn report(count: i64) -> String {
    let mut lines: Vec<String> = vec![];
    for i in 0..count {
        let amount = i as f64 * 1.17 + 0.5;
        lines.push(format!("{i:05} {amount:10.2} {:<6}|", if i % 2 == 0 { "even" } else { "odd" }));
    }
    lines.join("\n")
}

fn main() {
    let mut total = 0;
    for _ in 0..5 {
        let text = report(100_000);
        total += text.chars().count() + text.matches("7.").count();
    }
    println!("{total}");
}
