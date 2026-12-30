"""Copies of a value that can be an object, and the smallest and the largest object by its own order."""

import copy


class Point:
    def __init__(self, x: int) -> None:
        self.x = x


def twin(x: int | Point | None) -> int | Point | None:
    return copy.copy(x)


a = Point(5)
b = twin(a)
print(b is a, b.x if isinstance(b, Point) else None, twin(5) == 5, twin(None) is None)


def twin2(x: Point | str) -> Point | str:
    return copy.copy(x)


c = twin2(a)
print(c is a, c.x if isinstance(c, Point) else None, twin2("a") == "a")


def twin3(x: float | None) -> float | None:
    return copy.copy(x)


print(twin3(2.5), twin3(None))


class A:
    def __init__(self, x: int) -> None:
        self.x = x

    def __lt__(self, other: "A") -> bool:
        return self.x < other.x


class B(A):
    def __lt__(self, other: "A") -> bool:
        return self.x > other.x


class C(A):
    pass


xs: list[A] = [A(2), C(1), A(3)]
print(min(xs).x, max(xs).x)
ys: list[A] = [B(2), B(1), B(3)]
print(min(ys).x, max(ys).x)
