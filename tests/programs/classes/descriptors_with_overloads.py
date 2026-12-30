"""Generic descriptors with several forms of `__get__`."""

import sys
from typing import Any, Self, overload


class Typed[T]:
    def __init__(self, default: T) -> None:
        self.default = default
        self.name = "?"

    def __set_name__(self, owner: type[Any], name: str) -> None:
        self.name = "_" + name

    @overload
    def __get__(self, obj: None, owner: type[Any]) -> Self: ...
    @overload
    def __get__(self, obj: object, owner: type[Any]) -> T: ...

    def __get__(self, obj: object | None, owner: type[Any]) -> Self | T:
        if obj is None:
            return self
        value: T = getattr(obj, self.name, self.default)
        return value

    def __set__(self, obj: object, value: T) -> None:
        setattr(obj, self.name, value)

    def __delete__(self, obj: object) -> None:
        delattr(obj, self.name)


class Settings:
    width = Typed(80)
    title = Typed("none")
    ratio = Typed[float](1.5)

    def __init__(self, width: int) -> None:
        self.width = width

    @classmethod
    def names(cls) -> str:
        return cls.width.name + cls.title.name


class More(Settings):
    items = Typed[list[int]]([1, 2])


a = Settings(len(sys.argv))
print(a.width, a.title, a.ratio, Settings.width.default, Settings.names())
a.title = "set"
a.ratio = 2.5
a.width += 5
print(a.width, a.title.upper(), a.ratio, vars(a))
del a.title
print(a.title, vars(a))
try:
    del a.title
except AttributeError as error:
    print("error:", error)
more = More(3)
more.items.append(5)
print(more.items, More.items.name, more.width, More(2**70).width)
print(type(Settings.width).__name__)
