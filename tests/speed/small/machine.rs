const PUSH: i64 = 0;
const ADD: i64 = 1;
const MUL: i64 = 2;
const LESS: i64 = 3;
const JUMP_IF: i64 = 4;
const LOAD: i64 = 5;
const STORE: i64 = 6;
const STOP: i64 = 7;

fn run(code: &[(i64, i64)], count: i64) -> i64 {
    let mut stack: Vec<i64> = vec![];
    let mut places = vec![0, 0, count];
    let mut at = 0;
    loop {
        let (op, value) = code[at];
        at += 1;
        match op {
            PUSH => stack.push(value),
            ADD => {
                let right = stack.pop().unwrap();
                *stack.last_mut().unwrap() += right;
            }
            MUL => {
                let right = stack.pop().unwrap();
                let left = stack.last_mut().unwrap();
                *left = (*left * right).rem_euclid(1_000_003);
            }
            LESS => {
                let right = stack.pop().unwrap();
                let left = stack.last_mut().unwrap();
                *left = (*left < right) as i64;
            }
            JUMP_IF => {
                if stack.pop().unwrap() != 0 {
                    at = value as usize;
                }
            }
            LOAD => stack.push(places[value as usize]),
            STORE => places[value as usize] = stack.pop().unwrap(),
            _ => return places[1],
        }
    }
}

fn main() {
    let code = vec![
        (LOAD, 1), (PUSH, 3), (MUL, 0), (LOAD, 0), (ADD, 0), (STORE, 1),
        (LOAD, 0), (PUSH, 1), (ADD, 0), (STORE, 0),
        (LOAD, 0), (LOAD, 2), (LESS, 0), (JUMP_IF, 0), (STOP, 0),
    ];
    println!("{}", run(&code, 2_000_000));
}
