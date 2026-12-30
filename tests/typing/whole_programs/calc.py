"""A calculator with tokens, a syntax tree and errors that know their place."""


class Token:
    def __init__(self, kind, text, position):
        self.kind = kind
        self.text = text
        self.position = position

    def __repr__(self):
        return f"{self.kind}:{self.text}"


class ParseError(Exception):
    def __init__(self, message, position):
        super().__init__(message)
        self.position = position


def tokenize(source):
    tokens = []
    i = 0
    while i < len(source):
        c = source[i]
        if c.isspace():
            i += 1
        elif c.isdigit():
            start = i
            while i < len(source) and (source[i].isdigit() or source[i] == "."):
                i += 1
            tokens.append(Token("number", source[start:i], start))
        elif c.isalpha():
            start = i
            while i < len(source) and source[i].isalnum():
                i += 1
            tokens.append(Token("name", source[start:i], start))
        elif c in "+-*/()=":
            tokens.append(Token("op", c, i))
            i += 1
        else:
            raise ParseError(f"unexpected {c!r}", i)
    tokens.append(Token("end", "", i))
    return tokens


class Node:
    def evaluate(self, env):
        raise NotImplementedError()


class Number(Node):
    def __init__(self, value):
        self.value = value

    def evaluate(self, env):
        return self.value


class Name(Node):
    def __init__(self, name):
        self.name = name

    def evaluate(self, env):
        if self.name not in env:
            raise KeyError(self.name)
        return env[self.name]


class Binary(Node):
    def __init__(self, op, left, right):
        self.op = op
        self.left = left
        self.right = right

    def evaluate(self, env):
        a = self.left.evaluate(env)
        b = self.right.evaluate(env)
        if self.op == "+":
            return a + b
        if self.op == "-":
            return a - b
        if self.op == "*":
            return a * b
        return a / b


class Parser:
    def __init__(self, tokens):
        self.tokens = tokens
        self.at = 0

    def peek(self):
        return self.tokens[self.at]

    def advance(self):
        token = self.tokens[self.at]
        self.at += 1
        return token

    def expression(self):
        left = self.term()
        while self.peek().text in ("+", "-"):
            op = self.advance().text
            left = Binary(op, left, self.term())
        return left

    def term(self):
        left = self.factor()
        while self.peek().text in ("*", "/"):
            op = self.advance().text
            left = Binary(op, left, self.factor())
        return left

    def factor(self):
        token = self.advance()
        if token.kind == "number":
            return Number(float(token.text))
        if token.kind == "name":
            return Name(token.text)
        if token.text == "(":
            inner = self.expression()
            self.advance()
            return inner
        raise ParseError("expected a value", token.position)


def run(lines):
    env = {}
    results = []
    for line in lines:
        target = None
        if "=" in line:
            target, line = line.split("=")
            target = target.strip()
        try:
            value = Parser(tokenize(line)).expression().evaluate(env)
        except ParseError as e:
            print("error at", e.position, e)
            continue
        except KeyError as e:
            print("unknown name", e)
            continue
        except ZeroDivisionError:
            print("division by zero")
            continue
        if target:
            env[target] = value
        results.append(value)
    return results


print(run(["x = 3 * (2 + 4)", "y = x / 4", "x + y - 1", "z + 1", "1 / 0", "2 $ 3", "(", "10"]))
