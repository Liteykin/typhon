struct Node {
    value: i64,
    next: Option<Box<Node>>,
}

fn build(size: i64) -> Option<Box<Node>> {
    let mut first = None;
    for i in 0..size {
        first = Some(Box::new(Node { value: i, next: first }));
    }
    first
}

fn reverse(mut node: Option<Box<Node>>) -> Option<Box<Node>> {
    let mut done = None;
    while let Some(mut this) = node {
        node = this.next.take();
        this.next = done;
        done = Some(this);
    }
    done
}

fn total(mut node: &Option<Box<Node>>) -> i64 {
    let mut result = 0;
    while let Some(this) = node {
        result += this.value;
        node = &this.next;
    }
    result
}

fn run(size: i64, rounds: i64) -> i64 {
    let mut result = 0;
    for _ in 0..rounds {
        result += total(&reverse(build(size)));
    }
    result
}

fn main() {
    println!("{}", run(10_000, 200));
}
