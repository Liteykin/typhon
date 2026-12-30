#[inline(never)]
fn check(value: i64) -> Result<i64, String> {
    if value % 3 == 0 {
        return Err(format!("bad value {value}"));
    }
    Ok(value * 2)
}

fn middle(value: i64) -> Result<i64, String> {
    Ok(check(value)? + 1)
}

fn outer(value: i64) -> Result<i64, String> {
    Ok(middle(value + 1)? - 1)
}

fn main() {
    let mut total = 0;
    for i in 0..1_000_000 {
        match outer(i) {
            Ok(value) => total += value,
            Err(error) => total += error.chars().count() as i64,
        }
    }
    println!("{total}");
}
