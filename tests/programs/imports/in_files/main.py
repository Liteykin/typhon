"""A package with a package in it, and names that mean different things in different files."""

import helpers
import shapes.solid.ball
import shapes.solid.ball as ball
from helpers import LIMIT, Counter, area as area_of, calls
from shapes import Square, circle, names

LIMIT = 3


class Mine(helpers.Counter):
    def up(self, by: int = 2) -> int:
        return super().up(by=by) * 100


def show(helpers: int) -> int:
    return helpers + 1


print(helpers.area(2.0), helpers.LIMIT, LIMIT, area_of(1.0))
print(helpers.calls, calls, names, shapes.names)
print(helpers.hyp(b=3.0, a=4.0), helpers.hyp(1.0), show(2))
print(circle.Circle(2.0), Square(3.0), shapes.Square(side=1.5).area())
print(shapes.solid.ball.make(1.0), ball.both(Square(2.0), ball.make(1.0)))
c: helpers.Counter = Mine(limit=9)
print(c.up(), c.up(by=1), __name__)
try:
    c.up(100)
except ValueError as error:
    print(error)
if __name__ == "__main__":
    print("this one is run")
