"""Attributes that `__init__` leaves out, or that another method sets."""

import sys


class A:
    def __init__(self) -> None:
        self.x = 1
        self.show()
        self.y = 2

    def show(self) -> None:
        print(self.x)
        if self.x > 1:
            print(self.y)


class C:
    count: int
    names: list[str]

    def start(self) -> "C":
        self.count = 0
        self.names = []
        return self

    def add(self, name: str) -> None:
        self.count += 1
        self.names.append(name)


a = A()
a.x = 5
a.show()
c = C()
c.start().add("p")
c.add("q")
print(c.count, c.names)
for one in [c, C()]:
    try:
        one.add("z")
    except AttributeError as error:
        print(error)
print(c.count, c.names)


class Table:
    def __init__(self, v: int) -> None:
        if v > 1:
            self.n = [v]
        self.s = v

    def setup(self) -> None:
        self.extra = "e" + str(self.s)
        self.table: dict[str, int] = {}

    def use(self) -> str:
        self.table["a"] = 1
        return self.extra + str(self.table)


a = Table(len(sys.argv))
b = Table(len(sys.argv) + 1)
print(b.n)
try:
    print(a.n)
except AttributeError as e:
    print(e)
b.setup()
print(b.use())
for x in [b, a]:
    try:
        print(x.use())
    except AttributeError as e:
        print(e)
