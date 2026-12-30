fn chunk(number: i64) -> Vec<u8> {
    number.to_string().into_bytes()
}

fn main() {
    let mut total = 0;
    for i in 0..5_000_000 {
        total += *chunk(i).last().unwrap() as i64;
    }
    println!("{total}");
}
