"""Exceptions, slots, class variables and class methods with several bases."""
import sys
from typing import ClassVar, Self


class AppError(Exception):
    def __init__(self, text: str, code: int = 1) -> None:
        super().__init__(text)
        self.code = code

    def show(self) -> str:
        return f"{type(self).__name__}({self.code}): {self}"


class Missing(AppError, KeyError):
    pass


class Bad(AppError, ValueError):
    def __init__(self, text: str) -> None:
        super().__init__(text, 7)


def fail(which: int) -> None:
    if which == 0:
        raise Missing("m", 3)
    if which == 1:
        raise Bad("b")
    raise KeyError("plain")


for which in range(3):
    try:
        fail(which)
    except KeyError as error:
        print("key", repr(error), error.args)
        if isinstance(error, AppError):
            print(error.show(), error.code)
    except AppError as error:
        print("app", error.show(), isinstance(error, ValueError), isinstance(error, KeyError))
for which in range(3):
    try:
        fail(which)
    except (ValueError, LookupError) as error:
        print(type(error).__name__, isinstance(error, AppError), error)


class Registry:
    names: ClassVar[list[str]] = []

    @classmethod
    def add(cls, name: str) -> int:
        cls.names.append(cls.__name__ + "." + name)
        return len(cls.names)

    @staticmethod
    def twice(n: int) -> int:
        return n * 2


class Maker:
    size = 5

    def __init__(self) -> None:
        self.made = 1

    @classmethod
    def make(cls) -> Self:
        new = cls()
        new.made += 1
        return new

    def me(self) -> Self:
        return self

    @property
    def double(self) -> int:
        return self.made * 2


class Both(Registry, Maker):
    size = 6


class Third(Maker, Registry):
    @property
    def double(self) -> int:
        return super().double + 100


print(Both.add("x"), Maker.make().made, Both.make().made, Both.names, Both.twice(4), Both.size)
both = Both.make().me()
print(both.add("y"), both.size, type(both).__name__, both.double, Third.make().double)


def ask(maker: Maker) -> tuple[int, int]:
    return maker.double, maker.size


print(ask(Maker()), ask(both), ask(Third()))
print(issubclass(Both, Maker), issubclass(Both, Registry), issubclass(Maker, Registry))
