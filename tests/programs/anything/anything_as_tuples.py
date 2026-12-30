"""An `Any` becomes a tuple with types of its own, or stays one that is compared and looked up."""

from typing import Any


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and self.x == other.x and self.y == other.y

    def __hash__(self) -> int:
        return hash((self.x, self.y))

    def __repr__(self) -> str:
        return f"P({self.x}, {self.y})"


def pair(x: Any) -> tuple[int, int]:
    p: tuple[int, int] = x
    return p


def named(x: Any) -> tuple[str, int]:
    p: tuple[str, int] = x
    return p


def row(x: Any) -> tuple[int, ...]:
    p: tuple[int, ...] = x
    return p


def deep(x: Any) -> tuple[tuple[int, str], tuple[float, ...]]:
    p: tuple[tuple[int, str], tuple[float, ...]] = x
    return p


def maybe(x: Any) -> tuple[int, int] | None:
    p: tuple[int, int] | None = x
    return p


def points(x: Any) -> tuple[Point, bool]:
    p: tuple[Point, bool] = x
    return p


print(pair((1, 2)), named(("a", 3)), row((1, 2, 3)), row(()), deep(((1, "x"), (1.5, 2.5))))
print(maybe(None), maybe((4, 5)), points((Point(1, 2), True)))
a, b = pair((7, 8))
print(a + b, named(("b" * 3, 1))[0] + "!")

d: Any = {(1, 2): "x"}
d[(3, 4)] = "y"
odd: list[Any] = [(3, 4), (3.0, 4), ("a", 4), (3,), (None, 1), 3, "a"]
print(d, d[(3, 4)], [x in d for x in odd])
del d[(1, 2)]
print(d, d.pop((3, 4)), d)
names: Any = {("a", 1): 1, ("b", 2): 2}
print(names[("a", 1)], names[("b", 2)], [x in names for x in odd])
at: Any = {(Point(1, 2), 1): "p", (Point(3, 4), 2): "q"}
print(at[(Point(3, 4), 2)], (Point(1, 2), 1) in at, (Point(1, 3), 1) in at)
nested: Any = {((1, 2), "a"): 1}
print(nested[((1, 2), "a")], ((1, 2), "b") in nested)
keys: set[tuple[int, int]] = {(1, 2), (5, 6)}
some: list[Any] = [(1, 2), (2, 1), "a", 5, None, (5, 6), (5, 6, 7)]
print([x in keys for x in some])
print(sorted([(2, "b"), (1, "a")]) == [(1, "a"), (2, "b")])
mixed: dict[tuple[int | str, float], int] = {(1, 2.0): 1, ("a", 0.5): 2}
these: list[Any] = [(1, 2), (1.0, 2.0), (True, 2), ("a", 0.5), ("a", 1), (1.5, 2), (None, 1)]
print([x in mixed for x in these])
wide: Any = {(1, None): 1, ("a", (1, 2)): 2, ((1, 2), "a"): 3}
print(wide[("a", (1, 2))], wide[(1, None)], [x in wide for x in these], ((1, 2), "a") in wide)
forms: dict[tuple[tuple[str, int] | tuple[str, str], int], int] = {(("a" * 2, 1), 1): 1, (("a", "b" * 2), 2): 2}
some = [(("a", "bb"), 2), (("aa", 1), 1), (("aa", 1), 2), (("a", "b", "c"), 1), (("aa", True), 1.0), ("aa", 1)]
print([x in forms for x in some])
