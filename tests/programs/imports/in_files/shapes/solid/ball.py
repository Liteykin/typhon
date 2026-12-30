from .. import circle
from ..square import Square


def make(r: float) -> circle.Circle:
    return circle.Circle(r)


def both(square: Square, c: circle.Circle) -> float:
    return square.area() + c.area()
