"""Decorators of methods, which overriding and `super()` go through."""

import functools
from collections.abc import Callable


def traced[**P, R](func: Callable[P, R]) -> Callable[P, R]:
    @functools.wraps(func)
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> R:
        print("->", func.__name__)
        result = func(*args, **kwargs)
        print("<-", func.__name__)
        return result

    return wrapper


def listed[**P, R](func: Callable[P, R]) -> Callable[P, list[R]]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> list[R]:
        return [func(*args, **kwargs)]

    return wrapper


class Shape:
    sides = 0

    def __init__(self, name: str) -> None:
        self.name = name

    @traced
    def area(self) -> float:
        return 0.0

    @property
    @traced
    def title(self) -> str:
        return self.name.title()

    @traced
    @listed
    def scaled(self, by: float = 2.0, *more: float) -> float:
        result = self.area() * by
        for m in more:
            result *= m
        return result

    @traced
    def __str__(self) -> str:
        return f"{self.name}: {self.area():.1f}"

    @staticmethod
    @traced
    def unit(size: int) -> "Square":
        return Square(float(size))


class Square(Shape):
    sides = 4

    def __init__(self, size: float) -> None:
        super().__init__("square")
        self.size = size

    @traced
    def area(self) -> float:
        return self.size**2


class Circle(Shape):
    def __init__(self, r: float) -> None:
        super().__init__("circle")
        self.r = r

    def area(self) -> float:
        return 3 * self.r**2


shapes: list[Shape] = [Shape("shape"), Square(2.0), Circle(1.0)]
for shape in shapes:
    print(shape.area(), shape.title, shape)
    print(shape.scaled(), shape.scaled(3.0), shape.scaled(1.0, 2.0, 3.0), shape.scaled(by=0.5))
print(Shape.unit(3).area())
