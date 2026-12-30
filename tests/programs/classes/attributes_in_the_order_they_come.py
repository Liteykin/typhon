"""`vars` where only the running program knows the order of the attributes."""

import sys
from dataclasses import dataclass
from typing import Any


class Namespace:
    def __init__(self, **values: Any) -> None:
        for name in values:
            setattr(self, name, values[name])

    def __repr__(self) -> str:
        return ", ".join(f"{name}={value!r}" for name, value in vars(self).items())


n = Namespace(b=1, a="x", c=[1, 2])
print(n)
n.d = 5.5
n.a = None
print(n, len(vars(n)), vars(n)["b"], "a" in n.__dict__)
del n.b
print(n.__dict__)
print([name for name in dir(n) if not name.startswith("__")])


class Mixed:
    level = 0

    def __init__(self, first: int) -> None:
        self.first = first
        for word in "one two".split():
            setattr(self, word, len(word) + first)
        self.last = "end"

    def more(self) -> None:
        self.late = 5
        self.level += 1


m = Mixed(len(sys.argv))
print(vars(m))
m.more()
print(vars(m))
del m.first
print(vars(m), hasattr(m, "first"))
m.first = 9
print(vars(m))
setattr(m, "last", "other")
setattr(m, "zero" + "s" * len(sys.argv), 0)
print(m.__dict__, m.level)
print([name for name in dir(m) if not name.startswith("__")])


@dataclass
class Data:
    x: int
    y: int = 5

    def __post_init__(self) -> None:
        self.sum = self.x + self.y


d = Data(1)
setattr(d, "x" * len(sys.argv), 7)
setattr(d, "zz" * len(sys.argv), 7)
print(d, vars(d), d == Data(7))


class Unsure:
    def __init__(self, flag: bool) -> None:
        if flag:
            self.a = 1
        self.b = 2

    def set(self) -> None:
        self.a = 5
        self.c = 7


for flag in (True, False):
    u = Unsure(flag)
    print(vars(u))
    u.set()
    print(vars(u))
