"""`None` is the same one, whatever else the types of two values allow."""

from dataclasses import dataclass
from fractions import Fraction
from typing import Any


@dataclass(frozen=True)
class Point:
    x: int


class Same:
    """Says for itself what it is equal to."""

    def __eq__(self, other: object) -> bool:
        return other is None or isinstance(other, int) and other == 1

    def __hash__(self) -> int:
        return 1


def number(n: int) -> int | None:
    return None if n == 0 else n


def wide(n: int) -> int | str | None:
    return None if n == 0 else n if n < 3 else "a"


def other(n: int) -> str | float | None:
    return None if n == 0 else 1.0 if n < 3 else "a"


def point(n: int) -> Point | None:
    return None if n == 0 else Point(n)


def point_or_text(n: int) -> Point | str | None:
    return None if n == 0 else Point(n) if n < 3 else "a"


def row(n: int) -> tuple[int, ...] | None:
    return None if n == 0 else (1, n)


def pair(n: int) -> tuple[int, int] | None:
    return None if n == 0 else (1, n)


def six(n: int) -> tuple[int, int, int, int, int, int] | None:
    return None if n == 0 else (1, n, 1, 1, 1, 1)


def half(n: int) -> Fraction | None:
    return None if n == 0 else Fraction(n, 2)


def same(n: int) -> Same | None:
    return None if n == 0 else Same()


def anything(n: int) -> object:
    return None if n == 0 else n


def whatever(n: int) -> Any:
    return None if n == 0 else n


def data(n: int) -> bytes | None:
    return None if n == 0 else b"a" * n


def partly(n: int) -> tuple[int | None, int] | None:
    return None if n == 0 else (None, 1) if n == 1 else (1, 2)


def pair_or_number(n: int) -> tuple[int, int] | int | None:
    return None if n == 0 else n if n == 1 else (1, n)


def compare() -> None:
    each = [(x, y) for x in range(4) for y in range(4)]
    print("numbers", [number(x) == wide(y) for x, y in each], [wide(x) != number(y) for x, y in each])
    print("unions", [wide(x) == other(y) for x, y in each])
    print("points", [point(x) == point_or_text(y) for x, y in each])
    print("rows", [row(x) == pair(y) for x, y in each], [pair(x) != row(y) for x, y in each])
    print("long", [six(x) == row(y) for x, y in each], [row(x) == six(y) for x, y in each])
    print("halves", [half(x) == number(y) for x, y in each], [number(x) == half(y) for x, y in each])
    print("own", [same(x) == number(y) for x, y in each], [number(x) == same(y) for x, y in each])
    print("sure", [1 == same(n) for n in range(2)], [1 != same(n) for n in range(2)], [1 == half(n) for n in range(3)])
    print("inside", [(number(x), 1) == (wide(y), 1) for x, y in each], [(row(x), 1) == (pair(y), 1) for x, y in each])
    print("lists", [[number(x)] == [wide(y)] for x, y in each], [[pair(x)] == [row(y)] for x, y in each])


def look() -> None:
    some = [wide(3), wide(1), wide(0), wide(0)]
    print("narrow in wide", [number(n) in some for n in range(3)], [some.count(number(n)) for n in range(3)])
    print("where", some.index(number(0)), some.index(number(1)))
    some.remove(number(0))
    print("removed", some)

    few = [number(0), number(1)]
    print("wide in narrow", [wide(n) in few for n in range(4)])
    print("wide in another", [wide(n) in [other(0), other(3)] for n in range(4)])
    print("nowhere", number(0) in [1, 2], number(0) in {1, 2}, wide(0) in [1, 2], {1: 2}.get(1) == number(0))
    print("range", [number(n) in range(3) for n in range(4)], [number(n) not in range(3) for n in range(4)])

    points = [point_or_text(3), point_or_text(0), point_or_text(1)]
    print("points", [point(n) in points for n in range(3)], points.index(point(0)))
    print("rows", [pair(n) in [row(0), row(1)] for n in range(3)], [six(n) in [row(0)] for n in range(2)])
    objects = [anything(2), anything(0)]
    print("objects", [number(n) in objects for n in range(3)], [pair(n) in objects for n in range(2)])
    each = [(x, y) for x in range(3) for y in range(3)]
    print("parts", [pair_or_number(x) in [partly(y)] for x, y in each], [pair(x) in [partly(y)] for x, y in each])


def keys() -> None:
    some = {wide(0), wide(1), wide(3)}
    print("set", [number(n) in some for n in range(3)])
    print("only none", number(0) in {wide(0)}, number(1) in {wide(0)}, wide(0) in {number(0)}, wide(3) in {number(0)})
    named = {wide(0): "none", wide(1): "one"}
    print("dictionary", [number(n) in named for n in range(3)], [named.get(number(n)) for n in range(3)])
    print("item", named[number(0)], named[number(1)])
    points = {point_or_text(0): 1, point_or_text(2): 2}
    print("points", [points.get(point(n), -1) for n in range(3)])
    print("rows", [pair(n) in {row(0), row(1)} for n in range(3)], [six(n) in {row(0)} for n in range(2)])
    print("objects", [number(n) in {anything(0), anything(1)} for n in range(3)])
    print("parts", [pair_or_number(n) in {partly(0), partly(2)} for n in range(3)])
    print("any", [{row(n): 1}.get(whatever(0)) for n in range(2)], [{data(n): 1}.get(whatever(0)) for n in range(2)])


def take() -> None:
    some = {0, 1}
    some.discard(number(0))
    print("nothing", some, {0: 1}.pop(number(0), 7))
    try:
        some.remove(number(0))
    except KeyError as error:
        print("no", error)
    some.discard(number(1))
    print("one", some)
    more = {wide(0), wide(1)}
    more.discard(number(0))
    print("none", more)
    named = {wide(0): "none", wide(1): "one"}
    print("taken", named.pop(number(2), "two"), named.pop(number(0), "two"), named)


compare()
look()
keys()
take()
