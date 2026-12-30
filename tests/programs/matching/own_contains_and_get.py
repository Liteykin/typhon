"""Patterns ask a class below `dict` in the way that Python does."""

import sys


class Plain(dict[str, int]):
    def __contains__(self, key: object) -> bool:
        return key == "z"


class Name(str):
    def __add__(self, other: str) -> str:
        return "own" + other


def f(x: dict[str, int] | Plain) -> tuple[bool, int]:
    return "a" in x, x["a"]


def g(x: str | int | Name) -> str:
    return str(x) if isinstance(x, int) else x + "b"


n = len(sys.argv)
print(f({"a": n}), f(Plain({"a": n})), g("a"), g(Name("a")), g(3))
