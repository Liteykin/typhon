fn fnv(text: &str) -> u32 {
    let mut value = 2_166_136_261u32;
    for letter in text.chars() {
        value = (value ^ letter as u32).wrapping_mul(16_777_619);
    }
    value
}

fn mix(mut state: u32) -> u32 {
    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;
    state
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog".repeat(100);
    let mut total = 0i64;
    for i in 0..500 {
        total ^= fnv(std::hint::black_box(&text)) as i64 + i;
    }
    let mut state = 2_463_534_242u32;
    for _ in 0..20_000_000 {
        state = mix(state);
        total += (state & 7) as i64;
    }
    println!("{total} {state}");
}
