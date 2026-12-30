"""Every way to set an attribute goes through `__setattr__`."""

import sys
from typing import Any


class Log:
    def __init__(self) -> None:
        self.a = 1
        self.items = [1, 2]
        self.maybe: int | None = None

    def __setattr__(self, name: str, value: Any) -> None:
        print("set", name, value)
        object.__setattr__(self, name, value)

    def __delattr__(self, name: str) -> None:
        print("del", name)
        object.__delattr__(self, name)


class More(Log):
    def __init__(self) -> None:
        super().__init__()
        self.b = "b"
        self.a, self.c = 5, 2.5

    def change(self) -> None:
        self.items = self.items + [3]
        self.b += "!"


m = More()
m.change()
print(m.a, m.b, m.c, m.items, m.maybe)
m.maybe = 4
if m.maybe is not None:
    print(m.maybe + 1)
m.items.append(4)
print(m.items)
del m.maybe
print(hasattr(m, "maybe"), hasattr(m, "a"))
try:
    del m.maybe
except AttributeError as error:
    print(error)
log: Log = m if len(sys.argv) < 9 else Log()
log.a = 7
print(log.a, m.a)
