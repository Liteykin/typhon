"""Uses of `getattr` and the like that can't work, or that aren't supported."""

import sys


class Point:
    def __init__(self, x: int) -> None:
        self.x = x
        self.name = "p"

    @property
    def double(self) -> int:
        return self.x * 2


point = Point(1)
name = sys.argv[0]
print(getattr(point, "y"))
setattr(point, "double", 5)
setattr(point, "x", "text")
delattr(point, "double")
delattr(point, "z")
print(getattr(point, 5))
setattr(point, name)
