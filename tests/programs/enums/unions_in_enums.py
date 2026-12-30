"""Enums whose members have values of several types, and generic classes with two types."""

from dataclasses import dataclass
from enum import Enum


class Mixed(Enum):
    A = 1
    B = "two"
    C = 2.5
    D = None

    def show(self) -> str:
        return f"{self.name}={self.value}"


for m in Mixed:
    print(m, m.value, m.show())
print(Mixed("two"), Mixed(1), Mixed(2.5))
v = Mixed.B.value
print(v)


class Pair[A, B]:
    def __init__(self, a: A, b: B) -> None:
        self.a = a
        self.b = b

    def either(self) -> A | B:
        return self.a


def first[T](items: list[T], default: T) -> T:
    return items[0] if items else default


p = Pair[int | str, float](1, 2.5)
print(p.a, p.b, p.either())
q = Pair(3, "x")
print(q.either())
xs: list[int | str] = []
print(first(xs, "none"), first(xs, 3), first([1, "a"], 2))


@dataclass
class Big:
    a: int | str | float | bool | list[int] | dict[str, int] | set[str] | None
    b: int | str = 1


bigs = [Big(1), Big("s"), Big(1.5), Big(True), Big([1]), Big({"a": 1}), Big([1, 2, 3]), Big({"q"}), Big(None, "b")]
for b in bigs:
    print(b, b == Big(1), b.a == 1, b.a is None)
    match b.a:
        case bool():
            print("bool")
        case int() | float():
            print("number")
        case [x]:
            print("list", x)
        case [x, y, z]:
            print('three', x, y, z)
        case {"a": n}:
            print('dict', n)
        case None:
            print("none")
        case str(s):
            print(s)
        case _:
            print("other")
bigs[0].a = "changed"
bigs[0].b = "too"
print(bigs[0])
total: tuple[int | str, int | str, int | str, int | str] = (1, "b", 3, "d")
for t in total:
    print(t, end=";")
print(total[1], total == (1, "b", 3, "d"), total == (1, "b", 3, 4))


def optional(x: str | int = 5, y: str | list[str] | None = None) -> list[str]:
    if y is None:
        y = []
    elif isinstance(y, str):
        y = [y]
    return y + [str(x)]


print(optional(), optional("a", "b"), optional(1, ["c", "d"]))
Number = int | float
type Text = str | list[str]


def flat(x: Text) -> str:
    return x if isinstance(x, str) else " ".join(x)


def add(*all: Number) -> Number:
    total: Number = 0
    for x in all:
        total += x
    return total


print(flat("a"), flat(["b", "c"]), add(1, 2), add(1, 2.5), add())
