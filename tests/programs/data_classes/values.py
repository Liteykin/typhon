"""Data classes that are copied into lists, returned and compared."""

from __future__ import annotations
from dataclasses import dataclass


@dataclass
class Vector:
    x: float
    y: float

    def add(self, other: Vector) -> Vector:
        return Vector(self.x + other.x, self.y + other.y)


@dataclass
class Pair:
    left: Vector
    n: int
    ok: bool


class Stack:
    items: list[int]

    def __init__(self) -> None:
        self.items = []

    def push(self, x: int) -> None:
        self.items.append(x)

    def pop(self) -> int:
        return self.items.pop()


class Span:
    low: int
    high: int

    def __init__(self, low: int, high: int) -> None:
        if low > high:
            self.low = high
            self.high = low
        else:
            self.low = low
            self.high = high
        self.size: int = self.high - self.low
        self.size += 1

    def has(self, x: int) -> bool:
        return self.low <= x <= self.high


@dataclass
class Named:
    items: list[int]
    at: Vector


def find(xs: list[Vector], x: float) -> Vector | None:
    for v in xs:
        if v.x == x:
            return v
    return None


def make(n: int) -> list[Pair]:
    return [Pair(Vector(float(i), 0.5), i, i % 2 == 0) for i in range(n)]


a = Vector(1.0, 2.0)
b = a.add(Vector(0.5, 0.25))
print(a, b, a == b, a == Vector(1.0, 2.0), a != b)
ps = make(4)
print(ps)
ps.reverse()
print(ps, ps[1].left.y, ps[-1])
ps.insert(1, Pair(a, 100, True))
print(ps.pop(0), ps.pop(), len(ps), ps)
ps.append(Pair(b, 7, False))
print(Pair(a, 100, True) in ps, Pair(a, 101, True) in ps)
s = Stack()
s.push(3); s.push(4)
t = s
t.push(5)
print(s.pop(), s.pop(), len(s.items))
q = Span(7, 3)
print(q.low, q.high, q.size, q.has(4), q.has(9))
vs = [a, b, Vector(3.0, 4.0)]
f = find(vs, 3.0)
print(f, find(vs, 9.0))
if f is not None:
    print(f.x, f.add(a))
g = find(vs, 9.0)
print(g is None, f == g, f == vs[2])
n = [Named([1, 2], a), Named([], b)]
m = n.copy() + n
m[0].items.append(3)
print(m, n == m, n[0] == m[2], m[1] == m[0])
n.clear()
print(n, m[0], len(m * 2))
opt: list[Vector | None] = [a, None, b]
print(opt, None in opt, a in opt)
opt[0] = None
opt[1] = b
print(opt, [v.x if v is not None else 0.0 for v in opt])
