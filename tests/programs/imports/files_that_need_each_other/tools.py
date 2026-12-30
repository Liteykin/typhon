from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from shapes import Shape
print("tools run")
COUNT = 5


def make(size: int) -> "Shape":
    from shapes import Shape

    return Shape(size)


def scale(x: int) -> int:
    import shapes

    return x * shapes.UNIT
