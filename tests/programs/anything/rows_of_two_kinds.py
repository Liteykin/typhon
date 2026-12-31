"""An `Any` and an `object` can both hold tuples of any length, whose items are again of either kind."""

from typing import Any


def kind(x: Any) -> str:
    match x:
        case {"a": value}:
            return f"a={value}"
        case (first, second):
            return f"two: {kind(first)} and {kind(second)}"
        case (first, *others):
            return f"first {kind(first)}, then {len(others)}"
        case [*_]:
            return "none"
        case _:
            return repr(x)


def depth(x: object) -> int:
    if isinstance(x, tuple):
        deepest = 0
        for part in x:
            deepest = max(deepest, depth(part))
        return deepest + 1
    return 0


def open_depth(x: Any) -> int:
    if isinstance(x, (list, tuple)):
        return max([open_depth(part) for part in x], default=0) + 1
    return 0


def same(one: object, two: Any) -> tuple[bool, bool, bool]:
    return one == two, two == one, (one, 1) == (two, 1)


def in_a_row(row: tuple[object, ...], other: tuple[Any, ...]) -> None:
    print(depth(row), depth(other), open_depth(row), open_depth(other), kind(row), kind(other))
    print(same(row, other), row[0] == other[0], (row[0], 1) == (other[0], 1))


values: list[object] = [[], (), (1, 2), ((1, "a"), 2.5), (1, (2, (3, 4)), None), {"a": 1}, {"a": (1, (2,))}, "text", None]
others: list[Any] = [(), (1, 2), ((1, "a"), 2.5), (1, (2, (3, 4)), None), [(1, 2), 3], {"a": 1}, "text"]
for value in values:
    print(kind(value), depth(value), open_depth(value), [value == other for other in others])
for other in others:
    print(kind(other), depth(other), open_depth(other), [other == value for value in values], other in values)
in_a_row((1, (2, "b")), (1, (2, "b")))
in_a_row(((1, 2), 3), ((1, 2), 4, 5))
