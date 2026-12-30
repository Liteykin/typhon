"""An interpreter for a small language: it reads a program into a tree, and walks the tree to run it."""

from dataclasses import dataclass
from enum import Enum

SOURCE = """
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
"""


class Operator(Enum):
    EQUAL = "=="
    LESS = "<"
    ADD = "+"
    SUBTRACT = "-"
    MULTIPLY = "*"
    DIVIDE = "/"
    REMAINDER = "%"


PRECEDENCE = {"==": 1, "<": 2, "+": 3, "-": 3, "*": 4, "/": 4, "%": 4}


@dataclass
class Number:
    value: int


@dataclass
class Name:
    name: str


@dataclass
class Binary:
    operator: Operator
    left: Expression
    right: Expression


@dataclass
class Call:
    function: str
    arguments: list[Expression]


type Expression = Number | Name | Binary | Call


@dataclass
class Assign:
    name: str
    value: Expression


@dataclass
class If:
    condition: Expression
    then: list[Statement]
    otherwise: list[Statement]


@dataclass
class While:
    condition: Expression
    body: list[Statement]


@dataclass
class Return:
    value: Expression


@dataclass
class Print:
    value: Expression


type Statement = Assign | If | While | Return | Print


@dataclass
class Function:
    parameters: list[str]
    body: list[Statement]


def tokenize(source: str) -> list[str]:
    tokens: list[str] = []
    at = 0
    while at < len(source):
        start = at
        at += 1
        if source[start].isspace():
            continue
        if source[start].isalnum():
            while at < len(source) and (source[at].isalnum() or source[at] == "_"):
                at += 1
        elif source[start : at + 1] == "==":
            at += 1
        tokens.append(source[start:at])
    return tokens


class Parser:
    def __init__(self, source: str) -> None:
        self.tokens = tokenize(source)
        self.at = 0

    def peek(self) -> str:
        return self.tokens[self.at] if self.at < len(self.tokens) else ""

    def take(self) -> str:
        if self.at == len(self.tokens):
            raise SyntaxError("the program ends too early")
        self.at += 1
        return self.tokens[self.at - 1]

    def accept(self, token: str) -> bool:
        if self.peek() != token:
            return False
        self.at += 1
        return True

    def expect(self, token: str) -> None:
        if not self.accept(token):
            raise SyntaxError(f"expected {token} and found {self.peek()}")

    def functions(self) -> dict[str, Function]:
        functions: dict[str, Function] = {}
        while self.accept("func"):
            name = self.take()
            self.expect("(")
            parameters: list[str] = []
            while not self.accept(")"):
                parameters.append(self.take())
                self.accept(",")
            functions[name] = Function(parameters, self.block())
        return functions

    def block(self) -> list[Statement]:
        self.expect("{")
        statements: list[Statement] = []
        while not self.accept("}"):
            statements.append(self.statement())
        return statements

    def statement(self) -> Statement:
        word = self.take()
        if word == "if":
            condition = self.expression()
            then = self.block()
            return If(condition, then, self.block() if self.accept("else") else [])
        if word == "while":
            condition = self.expression()
            return While(condition, self.block())
        if word not in ("return", "print"):
            self.expect("=")
        value = self.expression()
        self.expect(";")
        if word == "return":
            return Return(value)
        if word == "print":
            return Print(value)
        return Assign(word, value)

    def expression(self, lowest: int = 1) -> Expression:
        left = self.operand()
        while (precedence := PRECEDENCE.get(self.peek(), 0)) >= lowest:
            operator = Operator(self.take())
            left = Binary(operator, left, self.expression(precedence + 1))
        return left

    def operand(self) -> Expression:
        token = self.take()
        if token == "(":
            inner = self.expression()
            self.expect(")")
            return inner
        if token.isdigit():
            return Number(int(token))
        if not self.accept("("):
            return Name(token)
        arguments: list[Expression] = []
        while not self.accept(")"):
            arguments.append(self.expression())
            self.accept(",")
        return Call(token, arguments)


def apply(operator: Operator, left: int, right: int) -> int:
    match operator:
        case Operator.EQUAL:
            return int(left == right)
        case Operator.LESS:
            return int(left < right)
        case Operator.ADD:
            return left + right
        case Operator.SUBTRACT:
            return left - right
        case Operator.MULTIPLY:
            return left * right
        case Operator.DIVIDE:
            return left // right
        case Operator.REMAINDER:
            return left % right


class Interpreter:
    def __init__(self, source: str) -> None:
        self.functions = Parser(source).functions()
        self.calls = 0

    def call(self, name: str, arguments: list[int]) -> int:
        self.calls += 1
        function = self.functions[name]
        result = self.execute(function.body, dict(zip(function.parameters, arguments)))
        return 0 if result is None else result

    def evaluate(self, expression: Expression, scope: dict[str, int]) -> int:
        match expression:
            case Number(value):
                return value
            case Name(name):
                return scope[name]
            case Binary(operator, left, right):
                return apply(operator, self.evaluate(left, scope), self.evaluate(right, scope))
            case Call(function, arguments):
                return self.call(function, [self.evaluate(argument, scope) for argument in arguments])

    def execute(self, statements: list[Statement], scope: dict[str, int]) -> int | None:
        for statement in statements:
            match statement:
                case Assign(name, value):
                    scope[name] = self.evaluate(value, scope)
                case If(condition, then, otherwise):
                    branch = then if self.evaluate(condition, scope) else otherwise
                    if (result := self.execute(branch, scope)) is not None:
                        return result
                case While(condition, body):
                    while self.evaluate(condition, scope):
                        if (result := self.execute(body, scope)) is not None:
                            return result
                case Return(value):
                    return self.evaluate(value, scope)
                case Print(value):
                    print(self.evaluate(value, scope))
        return None


def main() -> None:
    interpreter = Interpreter(SOURCE)
    interpreter.call("main", [])
    print(f"{len(interpreter.functions)} functions, {interpreter.calls} calls")


main()
