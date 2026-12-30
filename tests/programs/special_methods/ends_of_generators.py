"""Generators let go of what they have when they are done."""

from collections.abc import Generator, Iterator


class A:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  -", self.name)


class Lexer:
    def __init__(self, text: str) -> None:
        self.text = text
        self.words = self.split()

    def split(self) -> Iterator[str]:
        for word in self.text.split():
            yield word

    def count(self) -> int:
        return len(list(self.words))

    def __del__(self) -> None:
        print("  - lexer")


def go(a: A) -> Generator[int]:
    b = A("b")
    yield 1
    c = A("c")
    yield 2
    print("last", a.name, b.name, c.name)


print(Lexer("a b c").count())
print("after")
g = go(A("a"))
print(next(g))
print(next(g))
print(next(g, None))
print("done")
h = go(A("h"))
print(next(h))
h = go(A("i"))
print("given up")
print(next(h))
h.close()
print("closed")
for n in go(A("loop")):
    print(n)
for n in go(A("broken")):
    break
print("end")
