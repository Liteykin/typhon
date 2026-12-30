"""Mixins together with `__init_subclass__`, `__del__`, `super` with arguments and values per class."""
import sys
from typing import Any, ClassVar


class Registered:
    known: ClassVar[list[str]] = []
    limit: ClassVar[int] = 1

    def __init_subclass__(cls, tag: str = "none", **options: Any) -> None:
        super().__init_subclass__(**options)
        cls.known.append(f"{cls.__name__}:{tag}")

    @classmethod
    def bump(cls, by: int) -> None:
        cls.limit += by

    def hello(self) -> str:
        return f"registered {self.limit}"


class Loud:
    volume: ClassVar[int] = 5

    def hello(self) -> str:
        return f"loud {self.volume} " + super().hello()

    def __del__(self) -> None:
        print("loud end", type(self).__name__)


class Both(Loud, Registered, tag="both"):
    def hello(self) -> str:
        return "both " + super(Both, self).hello()


class Below(Both, tag="below"):
    limit = 7

    def __del__(self) -> None:
        print("below end")
        super().__del__()


class Other(Registered):
    pass


n = len(sys.argv)
print(Registered.known)
Both.limit = n + 10
Loud.volume = 6
print(Registered.limit, Both.limit, Below.limit, Other.limit)
b, c, o = Both(), Below(), Other()
print(b.hello(), "|", c.hello(), "|", o.hello())
Both.volume = 9
print(Loud.volume, Both.volume, Below.volume, b.hello(), c.hello())
Other.bump(5)
Both.bump(1)
Below.bump(2)
print(Registered.limit, Other.limit, o.hello())
Registered.limit = 100
print(Registered.limit, Other.limit, Both.limit, b.limit, c.limit)
del b
print("after b")
del c
print("after c")


class Base:
    size: ClassVar[int] = 1
    name: ClassVar[str]


class Left(Base):
    def show(self) -> str:
        return f"left {self.size} {self.name}"


class Right(Base):
    size = 20

    @classmethod
    def grow(cls) -> int:
        cls.size += 1
        return cls.size


class Down(Left, Right):
    @classmethod
    def grow(cls) -> int:
        return super().grow() * 100


Base.name = "base"
d = Down()
print(d.show(), Down.grow(), Right.grow(), d.show(), Left().show())
Left.size = 7
Right.name = "right"
print(d.show(), Left().show(), Right.size, Base.size, Down.size)
Left.name = "left"
print(d.show(), Down.name, Right.name, Base.name)
