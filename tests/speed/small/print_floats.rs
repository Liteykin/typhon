use std::io::Write;

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for i in 0..300_000i64 {
        writeln!(out, "{:?}", i as f64 / 7.0).unwrap();
    }
}
