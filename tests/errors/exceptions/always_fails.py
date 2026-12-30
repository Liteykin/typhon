"""Everything that raises an exception each time it runs, each with the reason."""

import math
from pathlib import Path


def ratio(a: int, b: int) -> int:
    return a // b


def middle(n: int) -> int:
    return ratio(n, n - n)


class Half:
    def __init__(self, of: int, by: int) -> None:
        self.value = of / by


def largest(xs: list[int]) -> int:
    return max(xs)


def zero() -> int:
    return 1 // 0


def lists(xs: list[int]) -> None:
    ys = [1, 2]
    print(ys[2], ys[-3], xs[len(xs)])
    empty: list[int] = []
    print(empty.pop())
    print(xs[::0])


def parts() -> None:
    a, b = [1, 2, 3]


def more_parts() -> None:
    a, b, *rest = [1]


def texts() -> None:
    print(int("x"), int("3.5"), int("7", 40), float("abc"))
    print(chr(-1), ord("ab"), "abc"[3])
    print("a b".split(""), "a".ljust(5, "xy"))


def loops(n: int) -> int:
    for i in range(1, 5, 0):
        print(i)
    return n << -1


def files() -> None:
    open("x", "zz")
    open("x", "rb", encoding="utf-8")
    Path("x").open("rb", errors="strict")
    open("x", "wxb")
    open("x", "rbt")
    open("x", "rb", 0)


def endless(n: int) -> int:
    if n > 5:
        return endless(n - 1)
    return endless(n + 1) + 1


class Loud:
    def __str__(self) -> str:
        return f"<{self}>"


# None of these is certain to fail, or somebody expects it.


def caught() -> int:
    try:
        return int("x")
    except ValueError:
        return 0


def sometimes(flags: list[bool]) -> None:
    for i in (0, 1):
        if flags[i]:
            print(10 // i)


def on_purpose() -> None:
    raise ZeroDivisionError("division by zero")


def asserted() -> None:
    assert False, "nobody gets here"


def ends(n: int) -> int:
    return 0 if n == 0 else ends(n - 1)


def behind_a_test(n: int, flag: bool) -> int:
    if flag:
        return 10 // n
    return 0


def in_a_loop(xs: list[int], n: int) -> int:
    return sum([x // n for x in xs])


def after_a_test(n: int, flag: bool) -> int:
    if flag:
        print(n)
    return 10 // n


class Two:
    def __len__(self) -> int:
        return 2


class Wrong(Two):
    def __len__(self) -> int:
        return -1


def one_of_them(two: Two) -> int:
    return len(two)


def large(n: int) -> float:
    return 5 / (n * n >> 63)


def at_the_end(flag: bool) -> int:
    place = 1
    try:
        if flag:
            place = 3
            return 5
    finally:
        print([1, 2][place])
    return 1


def uses(flag: bool, xs: list[int]) -> None:
    print(behind_a_test(0, flag), in_a_loop(xs, 0), after_a_test(0, flag))
    print(one_of_them(Two() if flag else Wrong()), len(Wrong()), large(2**40))
    print(at_the_end(flag))


uses(False, [])
print(ratio(3, 0), middle(5), Half(1, 0).value)
print(ratio(3, 1), largest([1]), largest([]))
