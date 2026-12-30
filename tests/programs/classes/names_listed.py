"""What `dir` lists for classes, objects and values."""

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from typing import ClassVar


class Plain:
    pass


class A:
    n = 1
    kind: ClassVar[int] = 3

    def __init__(self) -> None:
        self.x = 1
        self.__hidden = 2

    def go(self) -> int:
        return self.__hidden

    @property
    def size(self) -> int:
        return 1

    @size.setter
    def size(self, value: int) -> None:
        self.x = value

    @staticmethod
    def make() -> int:
        return 3

    class Inner:
        z = 1


class Declared:
    x: int
    y: int = 2

    def __init__(self) -> None:
        self.x = 1


class B(A):
    def __init__(self) -> None:
        super().__init__()
        self.y = 2

    def __len__(self) -> int:
        return 3


class Slots:
    __slots__ = ("a",)

    def __init__(self) -> None:
        self.a = 1


@dataclass
class D:
    x: int
    y: int = 2
    z: list[int] = field(default_factory=list)


@dataclass(frozen=True, order=True)
class DF:
    x: int


@dataclass(slots=True)
class DS:
    x: int
    y: int = 1


class E(Exception):
    def __init__(self, code: int) -> None:
        super().__init__("no")
        self.code = code


class F(OSError):
    pass


class G[T]:
    def __init__(self, x: T) -> None:
        self.x = x


class Ab(ABC):
    @abstractmethod
    def f(self) -> int: ...


class Ac(Ab):
    def f(self) -> int:
        return 1


def public(names: list[str]) -> list[str]:
    return [name for name in names if not name.startswith("_")]


def here(a: int, b: int) -> None:
    c = a
    print(dir(), c)


print(dir(Plain), dir(Plain()))
print(dir(A), dir(A()), sep="\n")
print(dir(Declared), dir(Declared()), dir(B), dir(B()), sep="\n")
print(dir(Slots()), dir(Slots), dir(D), dir(D(1)), dir(DF), dir(DF(1)), dir(DS(1)), dir(DS), sep="\n")
print(dir(E), dir(E(1)), dir(F("a")), dir(ValueError()), dir(KeyError), sep="\n")
print(dir(G(1)), dir(Ab), dir(Ac()), sep="\n")
print(dir(1), dir(1.5), dir(True), dir("a"), dir([1]), dir({1: 2}), dir({1}), dir((1, "a")), dir(None), dir(b"a"), sep="\n")
print(dir(int), dir(str), dir(list), dir(bytes), dir(bool), sep="\n")
things: list[A] = [A(), B()]
for thing in things:
    print(public(dir(thing)))
    for name in dir(thing):
        if name.startswith("_A"):
            print(name)
print("go" in dir(A))
here(1, 2)


class Open:
    pass


thing = Open()
for name in ["zz", "a", "_m"]:
    setattr(thing, name, 1)
print([name for name in dir(thing) if not name.startswith("__")])
