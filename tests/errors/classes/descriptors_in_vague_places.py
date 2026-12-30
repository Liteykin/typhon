"""Values that are a descriptor for only some of the classes that their place can have."""

import sys


class Plain:
    def __init__(self, value: int) -> None:
        self.value = value


class Read(Plain):
    def __get__(self, obj: object, owner: type) -> int:
        return self.value


class Both(Read):
    def __set__(self, obj: object, value: int) -> None:
        self.value = value


shared: Read = Both(3) if len(sys.argv) < 9 else Read(4)


class First:
    one = Both(1)
    two = shared
    three = Read(2)


class Second:
    four: Plain = Read(5)


First.three = Read(6)
First.three = Both(6)


class Third:
    five = Both(1)


class Fourth(Third):
    pass


class Fifth(Third):
    five = Read(1)


Fourth.five = Both(2)
