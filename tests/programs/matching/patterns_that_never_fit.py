"""Patterns that never fit a value whose type only a test tells."""


def u(x: list[int] | int) -> list[int] | int:
    return x


def maybe(x: list[int] | None) -> list[int] | None:
    return x


def f(a: int) -> None:
    v1: list[int] | int = u([1])
    match v1:
        case (2, b):
            print("two", b)
        case (3, (1 | 2 | 3) as c):
            print("three", c)
        case [x]:
            print("one", x)
        case _:
            print("other")
    v2 = maybe([1, 2, 3])
    match v2:
        case [_, _, _, d]:
            print("four", d)
        case [_, *rest]:
            print("rest", rest)
        case _:
            print("other")
    flag = a > 1
    while a > 0:
        flag = not flag
        a -= 1
    print(flag, flag or a == 0)


f(1)
f(4)
