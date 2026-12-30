"""Descriptors that somebody uses in a wrong way."""

from typing import Any


class Whole:
    def __get__(self, obj: "Good", owner: type) -> int:
        return 1

    def __set__(self, obj: "Good", value: int) -> None:
        print(value)


class Gone:
    def __delete__(self, obj: object) -> None:
        print("deleted")


class Shown:
    def __get__(self, obj: Any, owner: type) -> str:
        return "shown"


class Good:
    whole = Whole()
    gone = Gone()
    shown = Shown()


class Bad:
    whole = Whole()


good = Good()
good.whole = "text"
good.whole += 0.5
print(Good.whole)
print(good.whole.upper(), good.shown + 1)
del good.whole
good.gone = 5
del good.shown
good.other = 3


class Short:
    def __get__(self, obj: object) -> int:
        return 1

    def __set_name__(self, owner: type) -> None:
        print(owner)


class Below(Good):
    def __init__(self) -> None:
        self.whole = "again"


def later(cls: type[Good]) -> int:
    return cls.whole


class Sets:
    def __init__(self) -> None:
        self.value = 1


class Hides(Sets):
    value = Whole()
