"""`f(**options)` for functions whose parameters all have names of their own."""

import sys
from dataclasses import dataclass


def area(width: int, height: int = 1, *, scale: int = 1) -> int:
    return width * height * scale


def label(name: str, /, prefix: str = "", *, end: str) -> str:
    return prefix + name + end


class Shape:
    def __init__(self, size: int, filled: bool = True) -> None:
        self.size = size
        self.filled = filled

    def grown(self, by: int = 1, times: int = 1) -> int:
        return self.size + by * times

    @staticmethod
    def of(size: int) -> Shape:
        return Shape(size)


class Square(Shape):
    def __init__(self, size: int, **options: bool) -> None:
        super().__init__(size, **options)

    def grown(self, by: int = 10, times: int = 1) -> int:
        return (self.size + by * times) ** 2


@dataclass
class Point:
    x: int | float
    y: int | float = 0

    def moved(self, **by: int) -> Point:
        return Point(self.x + by.get("x", 0), self.y + by.get("y", 0))


def only(size: int, *, fast: int = 1) -> int:
    return size * fast


def forward(*sizes: int, **options: int) -> int:
    return area(*sizes, **options)


def main(count: int) -> None:
    options = {"width": count + 1, "height": 3}
    print(area(**options), area(5, **{"scale": count}), area(2, height=4, **{"scale": 3}), area(2, **{"scale": 1}))
    print(label("x", **{"end": "!", "prefix": ">" * count}), label("y", **{"end": "."}))
    print(Shape(3, **{"filled": False}).filled, Shape(4, **{"filled": True}).size, Shape.of(**{"size": 7}).size)
    print(Square(3).filled, Square(3, filled=False).filled)
    shapes = [Shape(2), Square(2)]
    none: dict[str, int] = {}
    print([shape.grown(**{"times": 2}) for shape in shapes], [shape.grown(**none) for shape in shapes])
    print(Point(**{"x": 1, "y": 2}), Point(1.5, **{"y": 3}).moved(x=1), Point(0).moved(**{"y": count}))
    print(forward(2, 3), forward(2, height=5), forward(height=2, width=8, scale=2))

    def inner(a: int, b: int = 5) -> int:
        return a * 10 + b

    print(inner(**{"a": 1}), inner(1, **{"b": 2}), (lambda q, r=2: q - r)(**{"q": 9}))

    wrong: list[dict[str, int]] = [
        {},
        {"height": 1},
        {"width": 1, "heigth": 2},
        {"width": 1, "deep": 2},
        {"width": 1, "Scale": 2},
        {"unknown": 1},
    ]
    for given in wrong[: count + 9]:
        try:
            print(area(**given))
        except TypeError as error:
            print(error)
        try:
            print(area(1, **given))
        except TypeError as error:
            print(error)
        try:
            print(Shape(1, **{name: value > 0 for name, value in given.items()}).filled)
        except TypeError as error:
            print(error)
    try:
        print(area(1, height=3, **{"height": count}))
    except TypeError as error:
        print(error)
    try:
        print(label("x", **{"name": "y", "end": "z"}))
    except TypeError as error:
        print(error)
    try:
        print(label("x", **{"prefix": "y"}))
    except TypeError as error:
        print(error)
    try:
        print(shapes[1].grown(**{"tims": 3}))
    except TypeError as error:
        print(error)
    try:
        print(forward(1, 2, height=3), forward())
    except TypeError as error:
        print(error)
    for size in range(count + 2):
        try:
            print(only(*[1] * size, **{"fast": size}))
        except TypeError as error:
            print(error)
        try:
            print(only(*[1] * size, **none))
        except TypeError as error:
            print(error)
    for sizes in [[], [1], [1, 2], [1, 2, 3]][: count + 9]:
        for more in list[dict[str, int]]([{}, {"height": 7}, {"width": 5}, {"scale": 2}, {"other": 1}]):
            try:
                print(forward(*sizes, **more))
            except TypeError as error:
                print(sizes, more, error)
            try:
                print(label("n", *[str(size) for size in sizes], **{"end": "."}))
            except TypeError as error:
                print(sizes, more, error)


main(len(sys.argv))
