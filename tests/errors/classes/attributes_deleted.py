"""Deleting attributes that nobody can delete, or in ways that aren't supported."""

from dataclasses import dataclass
from typing import NamedTuple


@dataclass(frozen=True)
class Frozen:
    a: int


class Row(NamedTuple):
    a: int


@dataclass
class Data:
    a: int


class Plain:
    kind = "plain"

    def __init__(self, n: int) -> None:
        self.n = n
        self.text = "text"

    @property
    def double(self) -> int:
        return self.n * 2

    def show(self) -> None:
        print(self.n)


class Slots:
    __slots__ = ("n",)

    def __init__(self) -> None:
        self.n = 1


def match_it(plain: Plain) -> None:
    match plain:
        case Plain(n=1):
            print("one")


frozen = Frozen(1)
del frozen.a
row = Row(1)
del row.a
data = Data(1)
del data.a
plain = Plain(1)
del plain.wrong
del plain.double
del plain.kind
del plain.n
plain.n = 3
print(vars(plain))
slots = Slots()
slots.other = 1
print(slots.other)
number = 5
del number.real
delattr(plain, "wrong")
setattr(plain, "text", 5)
del plain.show
