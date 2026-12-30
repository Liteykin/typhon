"""A tuple without anything in it is a value like any other."""

import sys


def nothing(count: int) -> tuple[()]:
    return ()


def show(all: tuple[()]) -> int:
    print(all, len(all), bool(all))
    return len(all)


def maybe(all: tuple[()] | None) -> str:
    if all:
        return "never"
    return "none" if all is None else f"{all}"


class Holder:
    def __init__(self, all: tuple[()], number: int) -> None:
        self.all = all
        self.number = number


count = len(sys.argv)
print(nothing(count), show(nothing(count)), maybe(nothing(count)), maybe(None))
several: list[tuple[()]] = [nothing(count), ()]
print(several, () in several, nothing(count) == (), hash(nothing(count)) == hash(()))
print(Holder(nothing(count), count).all, nothing(count) + (count,), (nothing(count), 1))
pairs: dict[tuple[()], int] = {nothing(count): count}
print(pairs, pairs[()])
