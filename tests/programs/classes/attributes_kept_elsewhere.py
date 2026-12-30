"""Classes that keep what is set in a dictionary, and slots with a `__setattr__`."""

import sys
from typing import Any, NoReturn


class Slots:
    __slots__ = ("x", "y")

    def __init__(self, x: int) -> None:
        self.x = x

    def __setattr__(self, name: str, value: Any) -> None:
        print("->", name)
        object.__setattr__(self, name, value)


s = Slots(4)
print(s.x)
s.y = "y"
print(s.y)


class Attr:
    def __init__(self) -> None:
        self._data: dict[str, int] = {}

    def __getattr__(self, name: str) -> int:
        try:
            return self._data[name]
        except KeyError:
            raise AttributeError(name) from None

    def __setattr__(self, name: str, value: Any) -> None:
        if name.startswith("_"):
            super().__setattr__(name, value)
        else:
            self._data[name] = value

    def __delattr__(self, name: str) -> None:
        del self._data[name]


a = Attr()
a.x = 5
a.y = len(sys.argv) + 1
print(a.x, a.y, a._data)
a.x = a.x * 2
print(a.x)
del a.x
try:
    print(a.x)
except AttributeError as error:
    print(type(error).__name__, error)
print(hasattr(a, "x"), hasattr(a, "y"))


class Never:
    def __getattr__(self, name: str) -> NoReturn:
        raise AttributeError(f"never {name}")


try:
    Never().x
except AttributeError as error:
    print(error)


class Upper:
    def __init__(self) -> None:
        self.name = "abc"
        self.count = 1

    def __getattribute__(self, name: str) -> Any:
        value = object.__getattribute__(self, name)
        if isinstance(value, str):
            return value.upper()
        return value

    def twice(self, times: int = 2, *, end: str = "") -> str:
        return self.name * times + end


u = Upper()
print(u.name, u.count + 1, u.twice(), u.twice(3, end="!"))
u.count += 1
print(u.count)
print(getattr(u, "name"), getattr(u, "nothing", None))
