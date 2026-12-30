"""After a test for `bool`, an `int` that was an `object` is no `bool` any more."""

from typing import Any


class Shape:
    pass


class Square(Shape):
    side = 2


def double(n: int) -> int:
    return n * 2


def kind(x: object) -> str:
    if isinstance(x, bool):
        return f"bool {x}"
    if isinstance(x, int):
        return f"int {double(x)}"
    elif isinstance(x, (str, float)):
        return f"plain {x}"
    if isinstance(x, Square):
        return f"square {x.side}"
    return "shape" if isinstance(x, Shape) else "else"


def number(x: Any) -> int:
    if isinstance(x, (bool, str)):
        raise TypeError("no number")
    if isinstance(x, (int, str)):
        return double(x)
    return -1


def both_ways(x: object, first: bool) -> int:
    if first:
        if isinstance(x, bool):
            return 0
    elif isinstance(x, (bool, list)):
        return 1
    return double(x) if isinstance(x, int) else 2


def not_any_more(x: object) -> str:
    if isinstance(x, bool):
        return "early"
    others: list[object] = [True, 3]
    x = others[len(str(x))]
    if isinstance(x, bool):
        return "late"
    return str(x)


for value in (True, 5, "a", 1.5, Square(), Shape(), None, [1]):
    print(kind(value), both_ways(value, True), both_ways(value, False))
print(number(4), number(None), not_any_more(True), not_any_more(""), not_any_more(7))
try:
    print(number(True))
except TypeError as error:
    print(error)
