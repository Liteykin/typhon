"""Tuples, lists, sets and dictionaries where `None` is the only value, next to values of other types."""


class Point:
    def __init__(self, x: int) -> None:
        self.x = x


def ints(x: int | None) -> list[bool]:
    return [x in (None, None), x in (None,), x in [None], x in {None}, x in {None: 1}, x not in (None, None)]


def texts(x: str | None) -> list[bool]:
    return [x in (None, None), x in [None, None], x in {None}, x in {None: "a"}]


def floats(x: float | None) -> list[bool]:
    return [x in (None, None), x in [None], x in {None: 1.5}]


def pairs(x: tuple[int, str] | None) -> list[bool]:
    return [x in (None, None), x in [None], x in {None}]


def points(x: Point | None) -> list[bool]:
    return [x in (None, None), x in [None]]


def several(x: int | str | None) -> list[bool]:
    return [x in (None, None), x in [None], x in {None: 0}]


print(ints(None), ints(0), ints(-1), ints(2**70))
print(texts(None), texts(""), texts("None"))
print(floats(None), floats(0.0), floats(1.5))
print(pairs(None), pairs((0, "")))
print(points(None), points(Point(0)))
print(several(None), several(0), several(""))
print(None in (None, None), None in [None], None in {None: 1})
