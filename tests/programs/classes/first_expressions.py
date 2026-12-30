"""A list of objects from several classes, gone over at the top of a program."""


class Shape:
    sides = 7


class Square(Shape):
    sides = 4


shapes: list[Shape] = [Shape(), Square()]
for shape in shapes:
    print(shape.sides)
