use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Result, Write};

fn fill(path: &str, count: i64) -> Result<()> {
    let mut f = BufWriter::new(File::create(path)?);
    for i in 0..count {
        writeln!(f, "line {i} has {} points", i * 7 % 1000)?;
    }
    f.flush()
}

fn total(path: &str) -> Result<i64> {
    let mut points = 0;
    for line in BufReader::new(File::open(path)?).lines() {
        let line = line?;
        if line.starts_with("line 1") {
            points += line.chars().count() as i64 + 1;
        }
    }
    Ok(points)
}

fn main() -> Result<()> {
    let path = "target/speed/lines.txt";
    fill(path, 1_000_000)?;
    println!("{} {}", total(path)?, total(path)?);
    Ok(())
}
