"""Generators in variables, lists and attributes, which go on where they stopped."""

from collections.abc import Iterator, Generator, Iterable


def count(start: int = 0, step: int = 1) -> Iterator[int]:
    n = start
    while True:
        yield n
        n += step


def pairs(xs: list[int], ys: list[str]) -> Iterator[tuple[int, str]]:
    for x in xs:
        for y in ys:
            if x == 3:
                break
            yield x, y
        else:
            yield x, "-"
    yield 0, "done"


def fib() -> Generator[int, None, None]:
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b


def words(text: str) -> Iterator[str]:
    word = ""
    for c in text + " ":
        if c == " ":
            if word:
                yield word
                word = ""
        else:
            word += c


def careful(items: list[str]) -> Iterator[float]:
    total = 0.0
    for item in items:
        try:
            value = float(item)
            yield value
            total += value
        except ValueError as e:
            yield -1.0
            print("bad", e)
    print("total", total)


class Lexer:
    def __init__(self, text: str) -> None:
        self.tokens = self.scan(text)
        self.token: str | None = None
        self.advance()

    def scan(self, text: str) -> Iterator[str]:
        i = 0
        while i < len(text):
            if text[i].isdigit():
                start = i
                while i < len(text) and text[i].isdigit():
                    i += 1
                yield text[start:i]
            elif text[i] == " ":
                i += 1
            else:
                yield text[i]
                i += 1

    def advance(self) -> None:
        self.token = next(self.tokens, None)

    def expression(self) -> int:
        value = self.term()
        while self.token in ("+", "-"):
            op = self.token
            self.advance()
            if op == "+":
                value += self.term()
            else:
                value -= self.term()
        return value

    def term(self) -> int:
        value = self.atom()
        while self.token == "*":
            self.advance()
            value *= self.atom()
        return value

    def atom(self) -> int:
        token = self.token
        assert token is not None
        self.advance()
        if token == "(":
            value = self.expression()
            assert self.token == ")"
            self.advance()
            return value
        return int(token)


def take(it: Iterator[int], n: int) -> list[int]:
    out: list[int] = []
    for x in it:
        out.append(x)
        if len(out) == n:
            break
    return out


c = count(10, 5)
print(next(c), next(c), next(c))
print(take(c, 3), take(c, 2), next(c))
p = pairs([1, 2, 3], ["a", "b"])
print(next(p))
for q in p:
    print(q)
print(next(p, None))
try:
    next(p)
except StopIteration:
    print("stopped")
f = fib()
print([next(f) for _ in range(15)])
w = words("the quick  brown fox")
print(next(w), list(w), list(w))
k = careful(["1", "x", "2.5"])
print(next(k))
print(list(k))
print(Lexer("2 * (3 + 4) - 10 * 2").expression())
gens: list[Iterator[int]] = [count(i, i) for i in range(1, 4)]
for _ in range(3):
    print([next(g) for g in gens])
