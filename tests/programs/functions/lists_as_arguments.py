"""`f(*items)` for functions, methods and classes, and what Python says if the length is wrong."""

from dataclasses import dataclass, field


def add(a: int, b: int) -> int:
    return a * 10 + b


def some(a: int, b: int = 5, c: int = 7) -> str:
    return f"{a} {b} {c}"


def rest(a: str, *more: str) -> str:
    return a + "|" + ",".join(more)


def named(a: int, b: int, *, scale: int = 1) -> int:
    return (a + b) * scale


@dataclass
class Point:
    x: int
    y: int
    more: int = field(default=9)


class Box:
    def __init__(self, w: int, h: int = 2) -> None:
        self.w, self.h = w, h

    def grow(self, dw: int, dh: int) -> int:
        return (self.w + dw) * (self.h + dh)

    @staticmethod
    def area(w: int, h: int) -> int:
        return w * h

    @classmethod
    def make(cls, w: int, h: int) -> "Box":
        return cls(w, h)


def three(a: int, b: int, c: int) -> int:
    return a + b + c


xs = [1, 2]
print(add(*xs), add(1, *[4]), some(*xs), some(*[1]), some(*[1, 2, 3]), some(0, *xs), some(*xs, c=9), some(9, *[]))
print(rest(*["a"]), rest(*["a", "b", "c"]), rest("x", *["a", "b"]), rest(*"abc"))
print(named(*xs), named(*xs, scale=3), Point(*xs), Point(*[3, 4]).y, Point(5, *[6]))
print(Box(*xs).w, Box(*[4]).h, Box(1, 1).grow(*xs), Box.area(*xs), Box.make(*xs).h)
print(
    add(*map(int, "3 4".split())),
    add(*(x for x in xs)),
    add(*{7: 1, 8: 2}),
    add(*range(2)),
    add(*(int(v) for v in "5,6".split(","))),
)
print(
    max(*xs), min(*xs), max(*xs, 9), min(5, *xs), max(*[1.5, 2.5]), max(3, *[1]), max("a", *["b", "c"]), min(1, 2, *xs)
)
for bad in ([1], [], [1, 2, 3]):
    try:
        print(add(*bad))
    except TypeError as e:
        print(e)
    try:
        print(some(1, 2, *bad))
    except TypeError as e:
        print(e)
    try:
        print(named(*bad, scale=2))
    except TypeError as e:
        print(e)
    try:
        print(Point(*bad))
    except TypeError as e:
        print(e)
    try:
        print(Box(*bad).grow(*bad))
    except TypeError as e:
        print(e)
    try:
        print(Box.area(*bad), Box.make(*bad).w)
    except TypeError as e:
        print(e)
    try:
        print(some(*bad, b=2))
    except TypeError as e:
        print(e)
    try:
        print(max(*bad))
    except TypeError as e:
        print(e)
    try:
        print(three(*bad))
    except TypeError as e:
        print(e)
    try:
        print(rest(*[str(b) for b in bad]))
    except TypeError as e:
        print(e)


def deep(parts: list[str]) -> int:
    return add(*[int(p) for p in parts])


print(deep(["1", "2"]))
