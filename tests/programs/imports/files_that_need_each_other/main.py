"""Files that import each other, partly inside of functions."""

import shapes
from tools import scale


def go() -> None:
    from shapes import Shape, UNIT
    import tools as t

    print(Shape(2).bigger().size, UNIT, t.COUNT, scale(3))


go()
if __name__ == "__main__":
    from tools import COUNT, scale as grow

    print(COUNT, grow(5))
