"""`match` of an `Any` with lists and dictionaries, and of tuples with types."""

from typing import Any


def show(x: Any) -> str:
    match x:
        case []:
            return "empty"
        case [1, *_]:
            return "starts with one"
        case [int(n)]:
            return f"one int {n}"
        case [a, b]:
            return f"two {a} {b}"
        case [first, *middle, "end"]:
            return f"{first} {middle} to the end"
        case {"kind": "point", "at": [x, y]}:
            return f"point {x} {y}"
        case {"items": [first, *rest], "name": str(name)}:
            return f"{name}: {first} then {rest}"
        case {"items": items}:
            return f"items {items}"
        case str(text):
            return f"text {text}"
        case None:
            return "nothing"
        case _:
            return f"other {x!r}"


things: list[Any] = [
    [], (), [1], (1, 2, 3), [5], (7,), ["a"], [2, 3], (2, "b"), ("x", 1.5), [2, 3, "end"], (2, 3, 4, "end"),
    ("s", "end"), {"kind": "point", "at": (3, 4)}, {"kind": "point", "at": [3, 4]}, {"kind": "point", "at": [3]},
    {"items": [1, 2], "name": "n"}, {"items": (1,), "name": "m"}, {"items": (), "name": "m"}, {"items": "abc"},
    "ab", None, 2.5, True, [None, None], [[1], (2, 3), {}], {"other": 1},
]
for thing in things:
    print(show(thing))


def typed(x: list[int] | tuple[int, ...] | str) -> int:
    match x:
        case [a, b]:
            return a * b
        case [a, *rest]:
            return a + len(rest)
        case str():
            return -1
        case _:
            return 0


print(typed([2, 3]), typed((2, 3)), typed([4]), typed((1, 2, 3, 4)), typed("ab"), typed([]), typed(()))


def parts(x: tuple[int, str] | list[str] | None) -> str:
    match x:
        case [a, b]:
            return f"{a}-{b}"
        case [a]:
            return a
        case None:
            return "none"
        case _:
            return "many"


print(parts((1, "a")), parts(["x", "y"]), parts(["z"]), parts([]), parts(None))
