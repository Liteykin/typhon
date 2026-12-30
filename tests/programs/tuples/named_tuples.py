"""`NamedTuple` with methods, defaults and operators, and as a plain tuple."""

import typing
from typing import NamedTuple


class Token(NamedTuple):
    kind: str
    text: str
    pos: int = 0

    def where(self) -> str:
        return f"{self.text} at {self.pos}"

    @property
    def length(self) -> int:
        return len(self.text)


class Vec(typing.NamedTuple):
    """A point."""

    x: float
    y: float

    def __add__(self, other: "Vec") -> "Vec":  # type: ignore[override]
        return Vec(self.x + other.x, self.y + other.y)

    def __mul__(self, by: float) -> "Vec":  # type: ignore[override]
        return Vec(self.x * by, self.y * by)

    def __neg__(self) -> "Vec":
        return Vec(-self.x, -self.y)

    def __str__(self) -> str:
        return f"<{self.x} {self.y}>"

    @classmethod
    def zero(cls) -> "Vec":
        return Vec(0.0, 0.0)


class Pair[T](NamedTuple):
    first: T
    second: list[T]


class Node(NamedTuple):
    name: str
    next: "Node | None" = None


def takes(t: tuple[str, str, int]) -> str:
    return t[0] + str(t[2])


def gives(n: int) -> tuple[float, float]:
    return tuple(Vec(float(n), 2.0))


def total(xs: tuple[float, ...]) -> float:
    return sum(xs)


def area(width: float, height: float) -> float:
    return width * height


token = Token("name", "abc")
print(token, repr(token), token.where(), token.length, token.kind, token[1], token[-1], len(token))
kind, text, pos = token
print(kind, text, pos, token == ("name", "abc", 0), token != Token("name", "abc", 1), token < Token("name", "b"))
print(("name", "abc", 0) == token, token[:2], token + (1,), "abc" in ["abc"])
print(takes(tuple(token)), gives(3), total(tuple(Vec(1.5, 2.5))), area(*Vec(2.0, 4.5)))
v = Vec(1.0, 2.0)
v += Vec(3.0, 4.0)
print(v, v * 2.0, -v, Vec.zero(), v + v, [v], sum(v), max(v), list(v), tuple(v), sorted(v, reverse=True))
for part in v:
    print(part)
tokens = [Token("b", "x", 3), Token("a", "z", 1), Token("a", "y", 2)]
print(sorted(tokens), max(tokens), min(tokens, key=lambda t: t.pos))
print(sorted(tokens, key=lambda t: t))
for i, (k, t, p) in enumerate(tokens):
    print(i, k, t, p)
print({t: t.pos for t in tokens}[Token("a", "z", 1)], hash(token) == hash(("name", "abc", 0)), len({*tokens, *tokens}))
print([t for k, t, _ in tokens if k == "a"], dict((k, p) for k, _, p in tokens))
pair = Pair(1, [2, 3])
one, more = pair
print(pair, one, more, Pair("a", ["b"]).second)
node = Node("a", Node("b"))
print(node.next.name if node.next else "", node.next.next is None if node.next else "")
match token:
    case Token("name", t):
        print("name", t)
    case _:
        print("other")
match token:
    case (k, t, 0):
        print("tuple", k, t)
    case _:
        print("other")
print("%s and %s, %d" % token, isinstance(token, Token), bool(token))
print(3.0 in Vec(1.0, 3.0), [*v, 1.0], (*v, "x"), all(v), any(v))
