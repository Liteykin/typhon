"""Attributes of classes that can be `None`, read through the class: each class has its own value."""


class Shape:
    sides: int | None = None
    ratio: float | None = 1.5
    is_round: bool | None = None
    name: str | None = None


class Square(Shape):
    sides = 4
    ratio = None
    is_round = False
    name = "square"


class Small(Square):
    pass


class Circle(Shape):
    ratio = 0.5
    is_round = True


def show(shape: Shape) -> None:
    print(shape.sides, shape.ratio, shape.is_round, shape.name)


print(Shape.sides, Shape.ratio, Shape.is_round, Shape.name)
print(Square.sides, Square.ratio, Square.is_round, Square.name)
print(Small.sides, Small.ratio, Small.is_round, Small.name)
print(Circle.sides, Circle.ratio, Circle.is_round, Circle.name)
for shape in (Shape(), Square(), Small(), Circle()):
    show(shape)
    print(type(shape).sides is None, [type(shape).sides], (shape.sides or 0) + 1)
Square.sides = 5
show(Small())
print(Square.sides, Small.sides, Shape.sides)
