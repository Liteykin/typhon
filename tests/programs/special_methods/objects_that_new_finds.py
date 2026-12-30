"""Objects that `__new__` finds or chooses."""

from dataclasses import dataclass
from typing import ClassVar, Self


class Symbol:
    """The same object for the same name."""

    known: ClassVar[dict[str, "Symbol"]] = {}

    def __new__(cls, name: str, value: int = 0) -> "Symbol":
        if name in cls.known:
            return cls.known[name]
        made = super().__new__(cls)
        cls.known[name] = made
        return made

    def __init__(self, name: str, value: int = 0) -> None:
        self.name = name
        self.value = value


a, b, c = Symbol("x", 1), Symbol("y"), Symbol("x")
print(a is c, a is b, a.name, a.value, b.name, len(Symbol.known))


class Shape:
    def __new__(cls, kind: str, size: int) -> "Shape":
        if cls is Shape:
            if kind == "circle":
                return super().__new__(Circle)
            return super().__new__(Square)
        return super().__new__(cls)

    def __init__(self, kind: str, size: int) -> None:
        print("shape", kind)
        self.size = size

    def area(self) -> float:
        return 0.0


class Circle(Shape):
    def __init__(self, kind: str, size: int) -> None:
        print("circle")
        super().__init__(kind, size)

    def area(self) -> float:
        return 3.0 * self.size**2


class Square(Shape):
    def area(self) -> float:
        return float(self.size**2)


for shape in [Shape("circle", 2), Shape("square", 3), Circle("other", 1), Square("square", 5)]:
    print(type(shape).__name__, shape.area())


@dataclass
class Pair:
    left: int
    right: int = 7

    def __new__(cls, left: int, right: int = 7) -> Self:
        print("pair", left, right)
        return object.__new__(cls)

    def __post_init__(self) -> None:
        self.left += 1


print(Pair(1), Pair(1, right=3), Pair(right=1, left=2) == Pair(2, 1))


class Low:
    def __new__(cls, *args: object, **options: object) -> Self:
        print("low", len(args), sorted(options))
        return super().__new__(cls)


class High(Low):
    def __new__(cls, n: int, *, name: str = "none") -> Self:
        print("high", n)
        return super().__new__(cls, n, name)

    def __init__(self, n: int, *, name: str = "none") -> None:
        self.n, self.name = n, name


class Higher(High):
    pass


h = High(1, name="h")
i = Higher(2)
print(h.n, h.name, i.n, i.name, type(i).__name__)


class Lazy:
    def __init__(self, n: int) -> None:
        print("init")
        self.n = n

    @classmethod
    def bare(cls, n: int) -> Self:
        made = cls.__new__(cls)
        made.n = n * 2
        return made

    @staticmethod
    def other(n: int) -> "Lazy":
        made = object.__new__(Lazy)
        made.n = n
        return made


print(Lazy(1).n, Lazy.bare(2).n, Lazy.other(3).n, Lazy.bare(1) is Lazy.bare(1))


class Number:
    def __new__(cls, text: str) -> int:
        print("a number")
        return int(text)


print(Number("12") + 1)


class Held:
    count = 0

    def __new__(cls) -> Self:
        cls.count += 1
        return super().__new__(cls)

    def __del__(self) -> None:
        print("gone")


def use() -> None:
    x = Held()
    y = Held()
    print(Held.count, x is y)


use()
kinds: list[type[Shape]] = [Circle, Square]
for kind in kinds:
    print(kind("k", 2).area())
