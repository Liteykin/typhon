"""Attributes and methods of classes that are asked for in ways that don't work."""


class Shape:
    count = 0

    def __init__(self, big: bool) -> None:
        if big:
            self.size = 5
        print(self.size)

    def area(self) -> int:
        return 1


class Box(Shape):
    sides = 4

    def tell(self) -> None:
        print(super().size, super().other, super().area)


def told(kind: type[Shape]) -> None:
    kind.count = 5
    kind.sides = 5
    print(kind.sides)


shape = Shape(True)
shape.area = 5
Shape.other = 5
print(Shape.other)
told(Box)
