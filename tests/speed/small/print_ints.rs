use std::io::Write;

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for i in 0..1_000_000i64 {
        writeln!(out, "{} {}", i * 7, -i).unwrap();
    }
}
