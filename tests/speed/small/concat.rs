fn build(count: i64) -> String {
    let mut out = String::new();
    for i in 0..count {
        out += "ab";
        if i % 100 == 0 {
            out += &i.to_string();
        }
    }
    out
}

fn main() {
    let mut total = 0;
    for _ in 0..20 {
        total += build(1_000_000).chars().count();
    }
    println!("{total}");
}
