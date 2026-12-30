fn names(count: usize) -> Vec<String> {
    let mut state: i64 = 42;
    let mut out = vec![];
    for _ in 0..count {
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
        out.push("user".to_string() + &state.to_string());
    }
    out
}

fn main() {
    let people = names(200_000);
    let mut total = 0;
    for _ in 0..5 {
        let mut sorted = people.clone();
        sorted.sort();
        total += sorted[1000].chars().count();
    }
    println!("{total} {}", people.contains(&"user5".to_string()) as i32);
}
