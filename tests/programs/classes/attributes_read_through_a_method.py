"""`__getattribute__`, also for methods and for functions taken out of an `Any`."""

import sys
from collections.abc import Callable
from typing import Any


class A:
    def __getattr__(self, name: str) -> str:
        return "no " + name


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def __setattr__(self, name: str, value: Any) -> None:
        print("set", name, value)
        super().__setattr__(name, value)

    def __delattr__(self, name: str) -> None:
        print("delete", name)
        super().__delattr__(name)

    def __getattribute__(self, name: str) -> Any:
        print("get", name)
        return super().__getattribute__(name)

    def size(self) -> int:
        return self.x * self.y


a = A()
print(a.other, a.more)
p = Point(len(sys.argv), 5)
p.x = 7
p.x += 3
print(p.x + 1, p.size())
del p.y
try:
    print(p.y)
except AttributeError as error:
    print(error)


class Plain:
    def __init__(self, x: int) -> None:
        self.x = x

    def size(self) -> int:
        return 5


for name in ["size"][: len(sys.argv)]:
    found: Any = getattr(Plain(1), name)
    function: Callable[[], int] = found
    print(function())
    p.y = 2
    print(getattr(p, name)())
