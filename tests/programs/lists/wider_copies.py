"""What is made for a place takes the type of that place."""

import sys


class Shape:
    def name(self) -> str:
        return "shape"


class Dot(Shape):
    def name(self) -> str:
        return "dot"


type Value = int | str | list[str] | None


class Box:
    def __init__(self, value: Value) -> None:
        self.value = value


def dots(n: int) -> list[Dot]:
    return [Dot() for _ in range(n)]


def shapes(n: int) -> list[Shape]:
    return list(dots(n))


def show(all: list[Shape]) -> str:
    return " ".join(shape.name() for shape in all)


def main(count: int) -> None:
    print(show(shapes(count)), show(list(dots(2))), show(dots(1) + [Shape()]))
    all: list[Shape] = [Shape()]
    all += dots(count)
    all.extend(dots(1))
    print(show(all), show(all + dots(1)), show(sorted(dots(2), key=lambda dot: dot.name())))
    some: set[Shape] = set(dots(2))
    print(len(some), len(some - set(all)), len(set(dots(1)) - some))
    copied: list[Shape] = dots(2)[:]
    print(show(copied))


main(len(sys.argv))
