//! An interpreter for a small language: it reads a program into a tree, and walks the tree to run it.

use std::collections::HashMap;

const SOURCE: &str = "
func fib(n) {
    if n < 2 { return n; }
    return fib(n - 1) + fib(n - 2);
}

func is_prime(n) {
    factor = 2;
    while factor * factor < n + 1 {
        if n % factor == 0 { return 0; }
        factor = factor + 1;
    }
    return 1 < n;
}

func collatz(n) {
    steps = 0;
    while 1 < n {
        if n % 2 == 0 { n = n / 2; } else { n = 3 * n + 1; }
        steps = steps + 1;
    }
    return steps;
}

func main() {
    print fib(24);
    primes = 0;
    longest = 0;
    best = 0;
    i = 1;
    while i < 10000 {
        primes = primes + is_prime(i);
        steps = collatz(i);
        if longest < steps {
            longest = steps;
            best = i;
        }
        i = i + 1;
    }
    print primes;
    print best * 1000 + longest;
}
";

#[derive(Clone, Copy)]
enum Operator {
    Equal,
    Less,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

enum Expression {
    Number(i64),
    Name(String),
    Binary(Operator, Box<Expression>, Box<Expression>),
    Call(String, Vec<Expression>),
}

enum Statement {
    Assign(String, Expression),
    If(Expression, Vec<Statement>, Vec<Statement>),
    While(Expression, Vec<Statement>),
    Return(Expression),
    Print(Expression),
}

struct Function {
    parameters: Vec<String>,
    body: Vec<Statement>,
}

fn tokenize(source: &str) -> Vec<&str> {
    let bytes = source.as_bytes();
    let mut tokens = vec![];
    let mut at = 0;
    while at < bytes.len() {
        let start = at;
        at += 1;
        if bytes[start].is_ascii_whitespace() {
            continue;
        }
        if bytes[start].is_ascii_alphanumeric() {
            while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_') {
                at += 1;
            }
        } else if source[start..].starts_with("==") {
            at += 1;
        }
        tokens.push(&source[start..at]);
    }
    tokens
}

fn binary_operator(token: &str) -> Option<(Operator, i64)> {
    Some(match token {
        "==" => (Operator::Equal, 1),
        "<" => (Operator::Less, 2),
        "+" => (Operator::Add, 3),
        "-" => (Operator::Subtract, 3),
        "*" => (Operator::Multiply, 4),
        "/" => (Operator::Divide, 4),
        "%" => (Operator::Remainder, 4),
        _ => return None,
    })
}

struct Parser<'a> {
    tokens: Vec<&'a str>,
    at: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a str {
        self.tokens.get(self.at).copied().unwrap_or("")
    }

    fn take(&mut self) -> &'a str {
        let token = self.tokens.get(self.at).expect("the program ends too early");
        self.at += 1;
        token
    }

    fn accept(&mut self, token: &str) -> bool {
        let found = self.peek() == token;
        self.at += found as usize;
        found
    }

    fn expect(&mut self, token: &str) {
        if !self.accept(token) {
            panic!("expected {token} and found {}", self.peek());
        }
    }

    fn functions(&mut self) -> HashMap<String, Function> {
        let mut functions = HashMap::new();
        while self.accept("func") {
            let name = self.take().to_string();
            self.expect("(");
            let mut parameters = vec![];
            while !self.accept(")") {
                parameters.push(self.take().to_string());
                self.accept(",");
            }
            functions.insert(name, Function { parameters, body: self.block() });
        }
        functions
    }

    fn block(&mut self) -> Vec<Statement> {
        self.expect("{");
        let mut statements = vec![];
        while !self.accept("}") {
            statements.push(self.statement());
        }
        statements
    }

    fn statement(&mut self) -> Statement {
        let word = self.take();
        if word == "if" {
            let condition = self.expression(1);
            let then = self.block();
            let otherwise = if self.accept("else") { self.block() } else { vec![] };
            return Statement::If(condition, then, otherwise);
        }
        if word == "while" {
            let condition = self.expression(1);
            return Statement::While(condition, self.block());
        }
        if word != "return" && word != "print" {
            self.expect("=");
        }
        let value = self.expression(1);
        self.expect(";");
        match word {
            "return" => Statement::Return(value),
            "print" => Statement::Print(value),
            _ => Statement::Assign(word.to_string(), value),
        }
    }

    fn expression(&mut self, lowest: i64) -> Expression {
        let mut left = self.operand();
        while let Some((operator, precedence)) = binary_operator(self.peek())
            && precedence >= lowest
        {
            self.at += 1;
            left = Expression::Binary(operator, Box::new(left), Box::new(self.expression(precedence + 1)));
        }
        left
    }

    fn operand(&mut self) -> Expression {
        let token = self.take();
        if token == "(" {
            let inner = self.expression(1);
            self.expect(")");
            return inner;
        }
        if let Ok(value) = token.parse() {
            return Expression::Number(value);
        }
        if !self.accept("(") {
            return Expression::Name(token.to_string());
        }
        let mut arguments = vec![];
        while !self.accept(")") {
            arguments.push(self.expression(1));
            self.accept(",");
        }
        Expression::Call(token.to_string(), arguments)
    }
}

fn apply(operator: Operator, left: i64, right: i64) -> i64 {
    match operator {
        Operator::Equal => (left == right) as i64,
        Operator::Less => (left < right) as i64,
        Operator::Add => left + right,
        Operator::Subtract => left - right,
        Operator::Multiply => left * right,
        Operator::Divide => left.div_euclid(right),
        Operator::Remainder => left.rem_euclid(right),
    }
}

struct Interpreter<'a> {
    functions: &'a HashMap<String, Function>,
    calls: i64,
}

impl<'a> Interpreter<'a> {
    fn call(&mut self, name: &str, arguments: impl Iterator<Item = i64>) -> i64 {
        self.calls += 1;
        let function = &self.functions[name];
        let mut scope = function.parameters.iter().map(String::as_str).zip(arguments).collect();
        self.execute(&function.body, &mut scope).unwrap_or(0)
    }

    fn evaluate(&mut self, expression: &'a Expression, scope: &HashMap<&'a str, i64>) -> i64 {
        match expression {
            Expression::Number(value) => *value,
            Expression::Name(name) => scope[name.as_str()],
            Expression::Binary(operator, left, right) => {
                apply(*operator, self.evaluate(left, scope), self.evaluate(right, scope))
            }
            Expression::Call(function, arguments) => {
                let values: Vec<i64> = arguments.iter().map(|argument| self.evaluate(argument, scope)).collect();
                self.call(function, values.into_iter())
            }
        }
    }

    fn execute(&mut self, statements: &'a [Statement], scope: &mut HashMap<&'a str, i64>) -> Option<i64> {
        for statement in statements {
            match statement {
                Statement::Assign(name, value) => {
                    let value = self.evaluate(value, scope);
                    scope.insert(name, value);
                }
                Statement::If(condition, then, otherwise) => {
                    let branch = if self.evaluate(condition, scope) != 0 { then } else { otherwise };
                    if let Some(result) = self.execute(branch, scope) {
                        return Some(result);
                    }
                }
                Statement::While(condition, body) => {
                    while self.evaluate(condition, scope) != 0 {
                        if let Some(result) = self.execute(body, scope) {
                            return Some(result);
                        }
                    }
                }
                Statement::Return(value) => return Some(self.evaluate(value, scope)),
                Statement::Print(value) => println!("{}", self.evaluate(value, scope)),
            }
        }
        None
    }
}

fn main() {
    let functions = Parser { tokens: tokenize(SOURCE), at: 0 }.functions();
    let mut interpreter = Interpreter { functions: &functions, calls: 0 };
    interpreter.call("main", [].into_iter());
    println!("{} functions, {} calls", functions.len(), interpreter.calls);
}
