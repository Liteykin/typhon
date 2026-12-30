struct Stack {
    items: Vec<i64>,
}

impl Stack {
    fn push(&mut self, x: i64) {
        self.items.push(x);
    }

    fn pop(&mut self) -> i64 {
        self.items.pop().unwrap()
    }
}

fn run(rounds: i64) -> i64 {
    let mut stack = Stack { items: vec![] };
    let mut total = 0;
    for i in 0..rounds {
        stack.push(i);
        stack.push(i * 3);
        total += stack.pop();
        if i % 3 == 0 {
            total -= stack.pop();
        }
    }
    total + stack.items.len() as i64
}

fn main() {
    println!("{}", run(20_000_000));
}
