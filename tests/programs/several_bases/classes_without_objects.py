"""Methods called by the name of a class that has no objects of its own."""
import sys
from collections.abc import Iterator
from typing import Any


class Base:
    def __init__(self, n: int) -> None:
        self.n = n

    def show(self) -> str:
        return f"Base{self.n}"


class Loud(Base):
    def show(self) -> str:
        return super().show().upper()


class Star(Base):
    kinds: list[str] = []

    def show(self) -> str:
        return "*" + super().show() + "*"

    @classmethod
    def add(cls, name: str) -> int:
        cls.kinds.append(cls.__name__ + name)
        return len(cls.kinds)

    @staticmethod
    def size(n: int) -> int:
        return n + 1


class Both(Loud, Star):
    def show(self) -> str:
        return Loud.show(self) + " " + Star.show(self) + " " + Base.show(self) + " " + super().show()


class Other(Star, Loud):
    def show(self) -> str:
        return Star.show(self) + Loud.show(self)


n = len(sys.argv) + 6
print(Both(n).show(), Other(n).show())
print(Star.add("x"), Star.size(3), Star.kinds, Both.add("y"))
print(Loud.show(Both(1)), Star.show(Other(2)), Star.show(Both(3)), Base.show(Both(4)))


def plain(x: Base) -> str:
    return Base.show(x)


print(plain(Both(1)), plain(Other(2)), plain(Base(3)))


class Plug:
    def __enter__(self) -> "Plug":
        print("in", type(self).__name__)
        return self

    def __exit__(self, *args: Any) -> None:
        print("out")


class Sized:
    items: list[int]

    def __len__(self) -> int:
        return len(self.items)

    def __iter__(self) -> Iterator[int]:
        return iter(self.items)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Sized) and self.items == other.items

    def __repr__(self) -> str:
        return f"{type(self).__name__}({self.items})"


class Bag(Plug, Sized):
    def __init__(self, *items: int) -> None:
        self.items = list(items)


class Box(Sized, Plug):
    def __init__(self, n: int) -> None:
        self.items = [n]


with Bag(1, 2, n) as bag:
    print(bag)
bag = Bag(1, 2)
box = Box(n)
print(len(bag), len(box), sorted(bag), bag == Bag(1, 2), bag == box, bag != box, bag, [box], bool(Bag()))
for x in box:
    print(x + 1)
