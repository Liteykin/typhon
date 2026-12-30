enum Error {
    Value(#[allow(dead_code)] String),
    Refused { code: i64, #[allow(dead_code)] text: String },
}

fn withdraw(balance: i64, amount: i64) -> Result<i64, Error> {
    if amount <= 0 {
        return Err(Error::Value("nothing to withdraw".to_string()));
    }
    if amount > balance {
        return Err(Error::Refused { code: amount - balance, text: "not enough".to_string() });
    }
    Ok(balance - amount)
}

fn step(balance: i64, amount: i64) -> Result<i64, Error> {
    Ok(withdraw(balance, amount)? + 3)
}

fn main() {
    let (mut balance, mut refused, mut missing, mut empty) = (1000_i64, 0_i64, 0_i64, 0_i64);
    let mut seed = 7_i64;
    for _ in 0..3_000_000 {
        seed = (seed * 1103515245 + 12345).rem_euclid(2147483648);
        match step(balance, seed.rem_euclid(40) - 2) {
            Ok(new) => balance = new,
            Err(Error::Refused { code, .. }) => {
                refused += 1;
                missing += code;
                balance += 500;
            }
            Err(Error::Value(_)) => empty += 1,
        }
    }
    println!("{balance} {refused} {missing} {empty}");
}
