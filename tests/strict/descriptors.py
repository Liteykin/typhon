"""Descriptors that can fail, and those that can't."""

import sys


class Safe:
    def __get__(self, obj: object, owner: type) -> int:
        return 1

    def __set__(self, obj: object, value: int) -> None:
        print(value)


class Loud:
    def __get__(self, obj: object, owner: type) -> int:
        raise ValueError("no")


class Picky:
    def __get__(self, obj: object, owner: type) -> int:
        return 1

    def __set__(self, obj: object, value: int) -> None:
        if value < 0:
            raise ValueError("too small")


class Thing:
    safe = Safe()
    loud = Loud()
    picky = Picky()


thing = Thing()
thing.safe = 3
thing.safe += 1
print(thing.safe)
try:
    print(thing.loud)
except ValueError:
    print("caught")
thing.picky = 5
thing.picky = len(sys.argv) - 5
print(thing.loud)
