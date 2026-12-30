"""Which `__eq__` and `__ne__` get called, with classes that only have one of them or decline."""

from __future__ import annotations

import sys


class Base:
    def __init__(self, name: str) -> None:
        self.name = name


class Plain(Base):
    pass


class Equal(Base):
    def __eq__(self, other: object) -> bool:
        print("  Equal.eq", self.name)
        return isinstance(other, Base) and other.name == self.name


class Declines(Base):
    def __eq__(self, other: object) -> bool:
        print("  Declines.eq", self.name)
        if not isinstance(other, Declines):
            return NotImplemented
        return other.name == self.name


class Both(Base):
    def __eq__(self, other: object) -> bool:
        print("  Both.eq", self.name)
        return isinstance(other, Both)

    def __ne__(self, other: object) -> bool:
        print("  Both.ne", self.name)
        return not isinstance(other, Both) or other.name != self.name


class OnlyNot(Base):
    def __ne__(self, other: object) -> bool:
        print("  OnlyNot.ne", self.name)
        if isinstance(other, OnlyNot):
            return other.name != self.name
        return NotImplemented


class Below(Both):
    def __eq__(self, other: object) -> bool:
        print("  Below.eq", self.name)
        return isinstance(other, Base) and other.name == self.name


class Data(Equal):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other)


def all_of(name: str) -> list[Base]:
    return [Plain(name), Equal(name), Declines(name), Both(name), OnlyNot(name), Below(name), Data(name)]


names = sys.argv[1:] or ["a", "b"]
ones = all_of(names[0])
others = all_of(names[0]) + all_of(names[1])
for one in ones:
    for other in [one] + others:
        print(type(one).__name__, type(other).__name__, other.name)
        print(one == other)
        print(one != other)
maybe: list[Base | None] = [None, *ones]
for left in maybe:
    for right in maybe:
        if left is None or right is None:
            print(left == right, left != right)
print([ones.index(one) for one in ones], [one in ones for one in others], ones.count(others[3]))
print(ones == others[:7], ones != others[:7], (ones[0], 1) == (others[0], 1), (ones[1], 1) != (others[1], 1))
print(maybe.index(None), maybe.count(None), None in maybe, maybe.index(ones[4]))
