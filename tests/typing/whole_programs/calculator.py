"""A recursive descent parser and evaluator for arithmetic."""

OPERATORS = {
    "+": lambda a, b: a + b,
    "-": lambda a, b: a - b,
    "*": lambda a, b: a * b,
    "/": lambda a, b: a / b,
}


class Token:
    def __init__(self, kind, text, position):
        self.kind = kind
        self.text = text
        self.position = position

    def __repr__(self):
        return f"Token({self.kind}, {self.text!r})"


class ParseError(Exception):
    def __init__(self, message, position):
        super().__init__(f"{message} at {position}")
        self.position = position


def tokenize(text):
    tokens = []
    i = 0
    while i < len(text):
        c = text[i]
        if c.isspace():
            i += 1
        elif c.isdigit() or c == ".":
            start = i
            while i < len(text) and (text[i].isdigit() or text[i] == "."):
                i += 1
            tokens.append(Token("number", text[start:i], start))
        elif c.isalpha():
            start = i
            while i < len(text) and text[i].isalnum():
                i += 1
            tokens.append(Token("name", text[start:i], start))
        elif c in "+-*/()":
            tokens.append(Token("op", c, i))
            i += 1
        else:
            raise ParseError(f"unexpected {c!r}", i)
    return tokens


class Parser:
    def __init__(self, tokens, names=None):
        self.tokens = tokens
        self.at = 0
        self.names = names or {}

    def peek(self):
        if self.at < len(self.tokens):
            return self.tokens[self.at]
        return None

    def take(self, *wanted):
        token = self.peek()
        if token is not None and token.text in wanted:
            self.at += 1
            return token
        return None

    def expression(self):
        value = self.term()
        while (sign := self.take("+", "-")) is not None:
            value = OPERATORS[sign.text](value, self.term())
        return value

    def term(self):
        value = self.factor()
        while (sign := self.take("*", "/")) is not None:
            value = OPERATORS[sign.text](value, self.factor())
        return value

    def factor(self):
        if self.take("-"):
            return -self.factor()
        if self.take("("):
            value = self.expression()
            if not self.take(")"):
                raise ParseError("missing )", self.at)
            return value
        token = self.peek()
        if token is None:
            raise ParseError("unexpected end", self.at)
        self.at += 1
        if token.kind == "number":
            return float(token.text)
        if token.kind == "name":
            if token.text not in self.names:
                raise ParseError(f"unknown name {token.text}", token.position)
            return self.names[token.text]
        raise ParseError(f"unexpected {token.text}", token.position)


def evaluate_with(text, names):
    parser = Parser(tokenize(text), names)
    return parser.expression()


for text in ["1 + 2 * 3", "(1 + 2) * 3", "-(4 - 6) / 4", "2 * x + 1", "1 +", "3 $ 4", "y"]:
    try:
        print(text, "=", evaluate_with(text, {"x": 2.5}))
    except ParseError as error:
        print(text, "->", error, error.position)
print(tokenize("a+1"))
