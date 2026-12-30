"""`hasattr` and `getattr` for classes, properties and objects that differ in what they have."""

import sys


class Shape:
    kind = "shape"

    def __init__(self, name: str) -> None:
        self.name = name

    def show(self) -> str:
        return f"<{self.name}>"

    @property
    def size(self) -> int:
        if self.name == "bad":
            raise AttributeError("no size")
        return len(self.name)


class Circle(Shape):
    def __init__(self, name: str, radius: float) -> None:
        super().__init__(name)
        self.radius = radius

    def show(self) -> str:
        return f"({self.name} {self.radius})"


class Empty:
    pass


def tell(shape: Shape) -> None:
    print(hasattr(shape, "radius"), getattr(shape, "radius", 0.0), getattr(shape, "radius", None))
    print(hasattr(shape, "size"), getattr(shape, "size", -1), hasattr(shape, "nothing"))
    print(hasattr(shape, "__len__"), hasattr(shape, "__dict__"), hasattr(shape, "__eq__"))


shapes = [Shape("a"), Circle("round", 2.5), Shape("bad")]
for shape in shapes:
    tell(shape)
both: list[Shape | Empty] = [Empty(), *shapes]
for one in both:
    print(hasattr(one, "name"), getattr(one, "name", "no name"), hasattr(one, "radius"))
many: list[int | str | list[int] | None | Shape] = [1, "a", [1], None, shapes[0]]
for thing in many:
    print(hasattr(thing, "__iter__"), hasattr(thing, "append"), hasattr(thing, "name"), hasattr(thing, "real"))
c = shapes[1]
delattr(c, "name")
print(hasattr(c, "name"), getattr(c, "name", "gone"))
setattr(c, "name", "again")
print(c.name, hasattr(c, "name"))
try:
    delattr(shapes[0], "name")
    print(getattr(shapes[0], "name"))
except AttributeError as error:
    print(error)
try:
    print(getattr(shapes[0], "radius"))
except AttributeError as error:
    print(error)
print(getattr(Shape, "kind", "?"), hasattr(Shape, "kind"), hasattr(Shape, "name"), hasattr(Shape, "show"))
