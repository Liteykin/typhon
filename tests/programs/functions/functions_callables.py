"""Classes, methods and built-in functions where a `Callable` is wanted."""

import math
from collections.abc import Callable
from dataclasses import dataclass


@dataclass
class Point:
    x: int
    y: int = 7

    def total(self, times: int = 1) -> int:
        return (self.x + self.y) * times

    @staticmethod
    def zero() -> "Point":
        return Point(0, 0)

    @classmethod
    def at(cls, x: int) -> "Point":
        return Point(x, x)


def apply(f: Callable[[int], int], v: int) -> int:
    return f(v)


def make(f: Callable[[int], Point], v: int) -> Point:
    return f(v)


def each(items: list[str], f: Callable[[str], str]) -> list[str]:
    return [f(item) for item in items]


print(apply(abs, -4), make(Point, 3), make(Point.at, 5))
print(each([" a ", "B"], str.strip), each(["x", "Yz"], str.upper))
p = Point(1, 2)
t = p.total
print(t(), t(3), t(times=4), apply(p.total, 10))
f = len
print(f("abc"), f("four"))
seen: list[int] = []
add = seen.append
add(4)
add(5)
print(seen)
ops: dict[str, Callable[[float], float]] = {"sqrt": math.sqrt, "abs": abs, "neg": lambda v: -v}
print([ops[k](2.25) for k in ["sqrt", "abs", "neg"]])
z = Point.zero
print(z(), Point.total(p, 2))
total: Callable[[Point], int] = Point.total
print(total(p))
convert: list[Callable[[str], int]] = [int, len, lambda s: s.count("1")]
print([c("111") for c in convert])


class Counter:
    def __init__(self) -> None:
        self.count = 0
        self.on_tick: list[Callable[[], None]] = []

    def tick(self) -> None:
        self.count += 1
        for f in self.on_tick:
            f()


a, b = Counter(), Counter()
a.on_tick.append(b.tick)
b.on_tick.append(lambda: print("b ticked", b.count))
a.tick()
a.tick()
print(a.count, b.count)
show: Callable[[str], None] = print
show("shown")
joined = ", ".join
print(joined(["a", "b"]))
get = {"a": 1}.get
print(get("a"), get("b"))
handlers = {"up": str.upper, "low": str.lower}
print(handlers["up"]("aB"), handlers["low"]("aB"))
