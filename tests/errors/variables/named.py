"""`:=` in the part of a condition that doesn't always run."""


def one(a: int) -> int:
    if a > 3 and (b := a * 2) > 7:
        print(b)
    return b


def two(a: int) -> int:
    if a > 3 or (b := a * 2) > 7:
        return b
    return b


def three(xs: list[int]) -> int:
    print([(last := x) for x in xs])
    return last


def four(a: int) -> int:
    n = "text"
    if (n := a) > 3:
        return a
    return 0


def five(xs: list[int]) -> bool:
    return any((big := x) > 3 for x in xs) and big > 5 or big < 0


def nine(a: int | None) -> int:
    if (b := a) or a is None:
        return b + 1
    return b
