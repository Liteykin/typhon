"""`type(x) is int` is no question about a `bool`."""

import sys


def a(x: int | str) -> str:
    return "int" if type(x) is int else "other"


def b(x: bool | int | str) -> str:
    if type(x) is int:
        y = x + 1
        return f"int {y}"
    if type(x) is bool:
        return f"bool {x}"
    return "other"


def c(x: bool | int | float | None) -> str:
    if type(x) is bool:
        return f"bool {x}"
    elif type(x) is int:
        return f"int {x}"
    elif type(x) == float:
        return f"float {x}"
    return "none"


def d(x: int) -> bool:
    return type(x) is int


def e(x: bool | str) -> str:
    return "int" if type(x) is int else "no"


def f(x: bool | int | str) -> str:
    return "not int" if type(x) is not int else "int"


def g(x: bool | int | str) -> str:
    return "no int" if type(x) != int else "int" + str(x)


def h(x: object) -> str:
    return "int" if type(x) is int else "bool" if type(x) is bool else "other"


def i(all: list[bool | int | str]) -> list[str]:
    return ["int" if type(x) is int else "other" for x in all]


n = len(sys.argv)
for v in (True, 1, "a"):
    print(b(v), f(v), g(v))
print(a(n), a("x"), c(n > 0), c(n), c(n / 2), c(None), d(n), e(n > 0))
print(h(n), h(n > 0), h('a'), i([True, 1, 'a']))
