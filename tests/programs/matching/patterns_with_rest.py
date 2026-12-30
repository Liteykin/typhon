"""Patterns with `**rest`, and names that get another type from each side of a `|`."""

import json
from typing import Any, TypedDict


class P:
    __match_args__ = ("x",)

    def __init__(self, x: int) -> None:
        self.x = x


class M(TypedDict):
    name: str
    year: int


def f(d: dict[str, int]) -> str:
    match d:
        case {"a": a, **rest}:
            return f"{a} {rest}"
        case {"b": 1 | 2 as b, **others} if others:
            return f"{b} and {others}"
        case {}:
            return "none"


def g(x: int | float | str | list[int] | P | None) -> str:
    match x:
        case int(n) | float(n):
            return f"number {n + 1}"
        case str(s):
            return s
        case [first, *_] | P(first):
            return f"list {first}"
        case None:
            return "none"
        case _:
            return "empty"


def h(x: Any) -> None:
    match x:
        case {"kind": "a", "v": v, **rest}:
            print("a", v, rest)
        case {"x": v} | {"y": v} | [v, _]:
            print("x or y", v)
        case str(v) | int(v) | [str(v)]:
            print("simple", v)
        case {**everything}:
            print("all", everything)
        case _:
            print("other")


def two(p: tuple[str, int] | list[str]) -> None:
    match p:
        case (str(a), int(b)) | [a, b]:
            print(a, b)
        case _:
            print("no")


print(f({"a": 1, "x": 2}), f({"b": 2, "c": 3}), f({"q": 1}), f({"a": 5}))
print(g(1), g(1.5), g("a"), g([4, 5]), g([]), g(P(3)), g(None))
for text in [
    '{"kind": "a", "v": [1], "z": null}', '{"y": 1.5}', '[1, 2]', '"t"', "4", '["k"]', '{"q": 1}', "null", "[]"
]:
    h(json.loads(text))
two(("a", 1))
two(["c", "d"])
two(["c"])
match {"a": 1, 2: 3}:
    case {"a": v, **more}:
        print(v, more)
