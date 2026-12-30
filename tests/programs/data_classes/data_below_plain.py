"""Plain classes with an `__init__` below a data class, and data classes below plain ones."""

from dataclasses import dataclass, field


@dataclass
class Polygon:
    sides: list[int] = field(default_factory=list)
    kind = "polygon"

    def add(self, side: int) -> None:
        self.sides.append(side)


class Rectangle(Polygon):
    def __init__(self, short: int, long: int) -> None:
        super().__init__()
        self.short = short
        self.long = long
        self.name = f"{short}x{long}"
        self.add(short)
        self.add(long)

    def area(self) -> int:
        return self.short * self.long


@dataclass
class Square(Rectangle):
    def __init__(self, side: int) -> None:
        super().__init__(side, side)

    def area(self) -> int:
        return super().area()


class Plain:
    def __init__(self, size: int) -> None:
        self.size = size


@dataclass
class Box(Plain):
    def __init__(self, size: int, label: str) -> None:
        super().__init__(size)
        self.label = label


@dataclass(order=True)
class Tiny(Square):
    def __init__(self) -> None:
        super().__init__(1)
        self.extra = [1]


a, b = Square(3), Square(3)
print(a, a == b, a != Square(4), a.area(), a.name, a.short, a.kind)
print(Rectangle(1, 2), Rectangle(1, 2) == Rectangle(1, 2))
print(Box(1, "a"), Box(1, "a") == Box(2, "b"), Box(5, "c").label, Box(6, "").size)
print(Tiny(), Tiny() < Tiny(), Tiny() <= Tiny(), Tiny().area(), Tiny().extra)
shapes: list[Polygon] = [a, Rectangle(2, 5), Polygon([1]), Tiny()]
for shape in shapes:
    print(shape, len(shape.sides), shape.area() if isinstance(shape, Rectangle) else 0)
