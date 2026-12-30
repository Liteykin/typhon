"""Mixins that need something from the class they are mixed into."""
import functools
import sys
from abc import ABC, abstractmethod
from typing import Any, Callable, Iterator, Protocol


class Named:
    name: str

    def hello(self) -> str:
        return f"hello {self.name}"


class Shape(ABC):
    @abstractmethod
    def area(self) -> float: ...

    @abstractmethod
    def title(self) -> str:
        return "shape"

    def text(self) -> str:
        return f"{self.title()} of {self.area():.1f}"


class Titled(ABC):
    def title(self) -> str:
        return "titled " + type(self).__name__

    @property
    @abstractmethod
    def size(self) -> int: ...


class Square(Titled, Shape):
    def __init__(self, side: float) -> None:
        self.side = side

    def area(self) -> float:
        return self.side**2

    def title(self) -> str:
        return super().title() + "!"

    @property
    def size(self) -> int:
        return int(self.side)


class NamedSquare(Named, Square):
    def __init__(self, name: str, side: float) -> None:
        super().__init__(side)
        self.name = name

    def __str__(self) -> str:
        return self.hello() + " " + self.text()


shapes: list[Shape] = [Square(2.0), NamedSquare("n", 3.0)]
for shape in shapes:
    print(shape.text(), isinstance(shape, Named), isinstance(shape, Titled))
    match shape:
        case NamedSquare(name=name, side=side):
            print("named", name, side)
        case Titled(size=size):
            print("titled", size)
    if isinstance(shape, Named):
        print(shape.hello(), shape.name)
print(NamedSquare("x", float(len(sys.argv))))


class Comparable:
    def key(self) -> tuple[int, str]:
        raise NotImplementedError

    def __lt__(self, other: "Comparable") -> bool:
        return self.key() < other.key()

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Comparable) and self.key() == other.key()

    def __hash__(self) -> int:
        return hash(self.key())


class Logging:
    log: list[str] = []

    def note(self, text: str) -> None:
        self.log.append(f"{type(self).__name__}: {text}")


class Item(Comparable, Logging):
    def __init__(self, n: int, s: str) -> None:
        self.n, self.s = n, s
        self.note(f"made {n}")

    def key(self) -> tuple[int, str]:
        return self.n, self.s


items = [Item(3, "c"), Item(1, "z"), Item(1, "a")]
print([item.key() for item in sorted(items)], min(items).s, len({Item(1, "a"), Item(1, "a")}))
print(Logging.log, Item.log is Logging.log)


class Events:
    def __init__(self) -> None:
        self.handlers: dict[str, list[Callable[[int], None]]] = {}

    def on(self, name: str, handler: Callable[[int], None]) -> None:
        self.handlers.setdefault(name, []).append(handler)

    def emit(self, name: str, value: int) -> None:
        for handler in self.handlers.get(name, []):
            handler(value)


class Counter:
    def __init__(self) -> None:
        self.total = 0

    def add(self, n: int) -> None:
        self.total += n


class Machine(Events, Counter):
    def __init__(self) -> None:
        Events.__init__(self)
        Counter.__init__(self)
        self.on("tick", self.add)
        self.on("tick", lambda n: self.add(n * 10))


machine = Machine()
for i in range(4):
    machine.emit("tick", i)
print(machine.total, len(machine.handlers))
machine.total = 5
machine.add(1)
print(machine.total)


def total(counter: Counter) -> int:
    counter.total += 1
    return counter.total


print(total(machine), total(Counter()))


class Walk:
    parts: tuple[int, ...]

    def __iter__(self) -> Iterator[int]:
        for part in self.parts:
            yield part * 2


class Tree(Named, Walk):
    def __init__(self) -> None:
        self.name = "tree"
        self.parts = (1, 2, 3)


print(list(Tree()), Tree().hello(), functools.reduce(lambda a, b: a + b, Tree()))
