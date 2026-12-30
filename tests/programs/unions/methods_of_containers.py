"""Methods of values that can be one of several dictionaries, lists or sets."""

from typing import Any


def f(only: int | dict[str, object] | dict[str, int]) -> None:
    if isinstance(only, dict):
        print(only.get("a"), only.keys(), len(only), only["a"])
        for a in only.items():
            print(a)
        print({str(a): b for a, b in only.items()}, [a for a in only.values()])
        x = only.copy()
        print(x, "a" in only)
        only.clear()
        print(only, x)


def g(only: list[str] | list[int] | set[int]) -> None:
    if isinstance(only, list):
        print(only.copy(), only.pop())
        only.reverse()
    print(only)
    for x in only:
        print(x)
    only.clear()


def h(only: object) -> None:
    if isinstance(only, dict):
        for name, value in only.items():
            print(name, value)
    if isinstance(only, list):
        for x in only:
            print(x)


def a(only: Any) -> None:
    h(only)


f(3)
f({"a": 1})
d: dict[str, object] = {"a": "x"}
f(d)
g([1, 2, 1])
g(["a", "b"])
g({1})
a(3)
a({"a": 1})
h([1, 2])
h({"k": 2})
h("x")


def count(only: dict[str, float] | dict[int, str] | tuple[int, ...]) -> int:
    if isinstance(only, tuple):
        return only.count(1)
    for key, value in only.items():
        print(key, value)
    return len(only.values())


print(count({"a": 1.5}), count({1: "b", 2: "c"}), count((1, 2, 1)))
