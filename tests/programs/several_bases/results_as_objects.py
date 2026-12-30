"""A method may return something narrower than the `object` of the one that it stands for."""

from typing import Protocol


class Base:
    def f(self) -> object:
        return "x"


class Plain:
    pass


class Made(Base):
    def f(self) -> Plain:
        return Plain()


class Counted(Base):
    def f(self) -> int:
        return 2


class Takes(Protocol):
    def write(self, text: str, /) -> object: ...


class Size:
    def write(self, text: str) -> int:
        return len(text)


class Copy:
    def write(self, text: str) -> list[str]:
        return [text]


def name(x: Base) -> str:
    return type(x.f()).__name__


def give(x: Takes) -> None:
    print(x.write("abc"))


print(name(Base()), name(Made()), name(Counted()))
give(Size())
give(Copy())
