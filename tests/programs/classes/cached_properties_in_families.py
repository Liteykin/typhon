"""`cached_property` in classes below others, in generic classes and in data classes."""

import sys
from dataclasses import dataclass
from functools import cached_property


class Base:
    def __init__(self, n: int) -> None:
        self.n = n

    @cached_property
    def double(self) -> int:
        print("double")
        return self.n * 2

    @cached_property
    def words(self) -> list[str]:
        return [str(self.n)] * self.n


class Below(Base):
    @cached_property
    def double(self) -> int:
        print("below")
        return self.n * 20


class Plain(Base):
    pass


class Early(Base):
    def __init__(self, n: int) -> None:
        super().__init__(n)
        print("early", self.double)
        self.after = self.double + 1


def use(b: Base) -> None:
    print(b.double, b.double, b.words, len(b.words))
    b.words.append("x")
    print(b.words)
    print(sorted(vars(b)))


for b in [Base(len(sys.argv)), Below(2), Plain(3), Early(4)]:
    use(b)


class Stack[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items

    @cached_property
    def first(self) -> T | None:
        print("first")
        return self.items[0] if self.items else None

    @cached_property
    def pairs(self) -> list[tuple[T, T]]:
        return list(zip(self.items, self.items[1:]))


s = Stack([1, 2, 3])
t = Stack(["a", "b"])
u: Stack[float] = Stack([])
print(s.first, s.first, t.first, u.first, u.first)
print(s.pairs, t.pairs, u.pairs)


@dataclass(frozen=True)
class Point:
    x: float
    y: float

    @cached_property
    def size(self) -> float:
        print("size")
        return (self.x**2 + self.y**2) ** 0.5


@dataclass
class Rect:
    w: int
    h: int = 2

    @cached_property
    def area(self) -> int:
        print("area")
        return self.w * self.h


p = Point(3.0, len(sys.argv) + 3.0)
print(p, p.size, p.size, p, p == Point(3.0, 4.0), hash(p) == hash(Point(3.0, 4.0)))
r = Rect(5)
print(r, r.area, r.area, r, r == Rect(5))
r.w = 100
print(r.area)
print(vars(r), vars(p))
big = Rect(10**20, 10**30)
print(big.area)
