"""Mixins that call what comes next."""
from abc import ABC, abstractmethod
import sys


class Store:
    def __init__(self, name: str) -> None:
        self.name = name
        self.saved: list[str] = []

    def save(self, text: str) -> int:
        self.saved.append(text)
        return len(self.saved)


class Loud:
    def save(self, text: str) -> int:
        print("saving", text)
        return super().save(text.upper())


class Twice:
    times: int = 2

    def save(self, text: str) -> int:
        last = 0
        for _ in range(self.times):
            last = super().save(text)
        return last


class LoudStore(Loud, Store):
    pass


class BothStore(Loud, Twice, Store):
    pass


class OtherStore(Twice, Loud, Store):
    times = 3


def use(store: Store, text: str) -> None:
    print(type(store).__name__, store.save(text), store.saved)


for store in [Store("a"), LoudStore("b"), BothStore("c"), OtherStore("d")]:
    use(store, "x n1.py"[-5:])


class Shape(ABC):
    @abstractmethod
    def area(self) -> float: ...

    def describe(self) -> str:
        return f"{type(self).__name__} with area {self.area():.2f}"


class Drawable(ABC):
    @abstractmethod
    def draw(self) -> str: ...

    def show(self) -> None:
        print(self.draw())


class Square(Shape, Drawable):
    def __init__(self, side: float) -> None:
        self.side = side

    def area(self) -> float:
        return self.side ** 2

    def draw(self) -> str:
        return "[" + "-" * int(self.side) + "]"


class Dot(Drawable, Shape):
    def area(self) -> float:
        return 0.0

    def draw(self) -> str:
        return "."


shapes: list[Shape] = [Square(3.0), Dot()]
for shape in shapes:
    print(shape.describe())
    if isinstance(shape, Drawable):
        shape.show()
        print(shape.area())
drawables: list[Drawable] = [Square(2.0), Dot()]
for drawable in drawables:
    drawable.show()
    match drawable:
        case Square(side=side):
            print("square", side)
        case Shape():
            print("shape", drawable.area())
