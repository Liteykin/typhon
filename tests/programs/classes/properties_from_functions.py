"""`property` with functions of the module and with a `lambda`."""

import sys


def area_of(shape: "Rect") -> int:
    return shape.w * shape.h


def set_area(shape: "Rect", value: int) -> None:
    shape.w, shape.h = value, 1


class Rect:
    def __init__(self, w: int, h: int) -> None:
        self.w = w
        self.h = h

    area = property(area_of, set_area)
    half = property(lambda self: self.w / 2)
    big = property(lambda self: self.w * 10**20, None, lambda self: print("no", self.w))
    name = property(fget=lambda r: f"{r.w}x{r.h}", doc="Its name")


class Pair[T]:
    def __init__(self, a: T, b: T) -> None:
        self.a = a
        self.b = b

    def _first(self) -> T:
        return self.a

    def _put(self, value: T) -> None:
        self.a = value

    first = property(_first, _put)
    both = property(lambda self: (self.a, self.b))


r = Rect(len(sys.argv), 5)
print(r.area, r.half, r.big, r.name)
r.area = 8
print(r.area, r.half + 1, r.big + 1, len(r.name))
del r.big
p, q = Pair("a", "b"), Pair(1, len(sys.argv))
print(p.first, q.first, p.both, q.both)
p.first = "z"
q.first += 5
print(p.first, q.first, p.both, q.both)
for name in sys.argv + ["area", "half", "name", "big"]:
    print(getattr(r, name, None))
