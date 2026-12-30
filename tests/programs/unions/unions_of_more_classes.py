"""Lists of objects from several classes: `in`, `index`, `match` and exceptions."""

from dataclasses import dataclass
from enum import Enum


@dataclass(frozen=True)
class Point:
    x: int
    y: int


@dataclass
class Circle:
    center: Point
    radius: float
    name: str = "circle"

    def area(self) -> float:
        return 3.0 * self.radius * self.radius


class Square:
    kind = "square"

    def __init__(self, side: float, name: str = "square") -> None:
        self.side = side
        self.name = name

    def area(self) -> float:
        return self.side * self.side

    def __repr__(self) -> str:
        return f"Square({self.side})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Square) and self.side == other.side

    def __hash__(self) -> int:
        return hash(self.side)


class Color(Enum):
    RED = 1
    BLUE = 2


class Special(Square):
    def area(self) -> float:
        return -1.0


type Shape = Circle | Square


def total(shapes: list[Shape]) -> float:
    return sum(s.area() for s in shapes)


def describe(s: Shape | Color | None) -> str:
    match s:
        case None:
            return "nothing"
        case Color.RED:
            return "red"
        case Color():
            return f"color {s.name}"
        case Circle(Point(0, 0), radius=r):
            return f"circle at the origin {r}"
        case Circle(name=name):
            return f"circle {name}"
        case Square():
            return f"{s!r} {s.name}"


shapes: list[Shape] = [Circle(Point(0, 0), 1.0), Square(2.0), Special(3.0, "sp"), Circle(Point(1, 2), 2.0, "c2")]
print(total(shapes))
for shape in shapes:
    print(shape, shape.name, describe(shape))
    shape.name = shape.name.upper()
    print(shape.name)
print(describe(None), describe(Color.RED), describe(Color.BLUE))
print(shapes)
print(
    shapes[1] == Square(2.0),
    shapes[0] == shapes[1],
    shapes[0] == Circle(Point(0, 0), 1.0, "CIRCLE"),
    Square(3.0) in shapes,
)
print(shapes.index(Square(3.0)), shapes.count(Square(9.0)))


def fail(n: int) -> int:
    try:
        if n == 0:
            raise ValueError("zero")
        if n == 1:
            raise KeyError("one")
        return n
    except (ValueError, KeyError) as e:
        error: ValueError | KeyError = e
        print(type(error).__name__, error, repr(error))
        return -1


print(fail(0), fail(1), fail(2))
keys: dict[Point | Color, str] = {Point(1, 2): "p", Color.RED: "r"}
print(keys, keys[Point(1, 2)], keys[Color.RED], Color.BLUE in keys)
mixed: set[Square | Point] = {Square(1.0), Point(1, 1), Square(1.0)}
print(len(mixed), Square(1.0) in mixed, Point(1, 1) in mixed)


class Leaf:
    def __init__(self, value: int) -> None:
        self.value = value

    def depth(self, *, start: int = 0) -> int:
        return start + 1


class Branch:
    def __init__(self, left: "Leaf | Branch", right: "Leaf | Branch") -> None:
        self.left = left
        self.right = right

    @property
    def value(self) -> int:
        return self.left.value + self.right.value

    def depth(self, *, start: int = 0) -> int:
        return max(self.left.depth(start=start + 1), self.right.depth(start=start + 1))


tree: Leaf | Branch = Branch(Leaf(1), Branch(Leaf(2), Leaf(3)))
print(tree.value, tree.depth())
if isinstance(tree, Branch):
    tree.left = Branch(tree.left, tree.right)
print(tree.value, tree.depth(start=10))
