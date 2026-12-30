"""`__new__` in generic and abstract classes, with errors and with arguments in any order."""
import sys
from abc import ABC, abstractmethod
from typing import Generic, Self, TypeVar

T = TypeVar("T")


class Box(Generic[T]):
    def __new__(cls, item: T) -> Self:
        print("box")
        return super().__new__(cls)

    def __init__(self, item: T) -> None:
        self.item = item


print(Box(1).item, Box("a").item)


class Cell[V]:
    def __new__(cls, *items: V) -> Self:
        print("cell", len(items))
        return super().__new__(cls)

    def __init__(self, *items: V) -> None:
        self.items = list(items)


xs = [1, 2, 3]
print(Cell(*xs).items, Cell[str]().items, Cell("a", *["b"]).items)


class Animal(ABC):
    def __new__(cls, name: str) -> Self:
        print("new", cls.__name__, name)
        return super().__new__(cls)

    def __init__(self, name: str) -> None:
        self.name = name

    @abstractmethod
    def noise(self) -> str: ...


class Dog(Animal):
    def noise(self) -> str:
        return self.name + " barks"


class Cat(Animal):
    def __init__(self, name: str) -> None:
        super().__init__(name + "!")

    def noise(self) -> str:
        return self.name + " purrs"


makers: list[type[Dog] | type[Cat]] = [Dog, Cat]
print([make("x").noise() for make in makers])


class Fails:
    def __new__(cls, n: int) -> Self:
        if n > 2:
            raise ValueError("too large")
        return super().__new__(cls)

    def __init__(self, n: int) -> None:
        if n > 1:
            raise KeyError(n)
        self.n = n


for n in range(4):
    try:
        print(Fails(n).n)
    except (ValueError, KeyError) as e:
        print(type(e).__name__, e)


class Counted:
    made = 0
    n: int = 5

    def __new__(cls) -> "Counted":
        Counted.made += 1
        self = object.__new__(cls)
        return self


print(Counted().n, Counted().n, Counted.made)


class Temperature:
    __slots__ = ("degrees",)

    def __new__(cls, degrees: float) -> "Temperature":
        return super().__new__(cls)

    def __init__(self, degrees: float) -> None:
        self.degrees = degrees


print(Temperature(3.5).degrees)


def order(text: str) -> str:
    print("arg", text)
    return text


class Two:
    def __new__(cls, a: str, b: str = "z") -> Self:
        print("two", a, b)
        return super().__new__(cls)

    def __init__(self, a: str, b: str = "z") -> None:
        self.ab = a + b


print(Two(order("1"), b=order("2")).ab, Two(b=order("3"), a=order("4")).ab, len(sys.argv))
