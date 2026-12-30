fn numbers(count: usize) -> Vec<i64> {
    let mut state: i64 = 42;
    let mut out = vec![];
    for _ in 0..count {
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
        out.push(state);
    }
    out
}

fn insertion_sort(xs: &mut [i64]) {
    for i in 1..xs.len() {
        let x = xs[i];
        let mut j = i;
        while j > 0 && xs[j - 1] > x {
            xs[j] = xs[j - 1];
            j -= 1;
        }
        xs[j] = x;
    }
}

fn main() {
    let mut xs = numbers(12_000);
    insertion_sort(&mut xs);
    println!("{} {} {}", xs[0], xs[6_000], xs[xs.len() - 1]);
}
