"""Patterns that Python doesn't allow, such as a name twice or a case after `case x`."""


def one(p: Point, n: int) -> None:
    match n:
        case x:
            print(x)
        case 2:
            print(2)


def two(n: int) -> None:
    match n:
        case x | 2:
            print(2)


def three(xs: list[int]) -> None:
    match xs:
        case [a, a]:
            print(a)


def four(xs: list[int]) -> None:
    match xs:
        case [a, 1] | [2, b]:
            print(a)


def five(xs: list[int]) -> None:
    match xs:
        case [*a, 1, *b]:
            print(a)


def six(n: int) -> None:
    match n:
        case 1:
            print(1)
        print(2)


def seven(n: int) -> None:
    match n:
        case 1
            print(1)


def eight(n: int) -> None:
    match n:
        case f"{n}":
            print(1)
        case n + 1:
            print(1)


def nine(n: int) -> None:
    match n:
        print(n)
