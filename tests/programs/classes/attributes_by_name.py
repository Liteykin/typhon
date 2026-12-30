"""Attributes that a program names in a text, and what it asks about its classes."""


class Shape:
    sides = 0

    def __init__(self, name: str) -> None:
        self.name = name
        self.size = 1.5

    @property
    def area(self) -> float:
        return self.size**2

    def grown(self, by: float) -> float:
        return self.size + by


class Square(Shape):
    sides = 4


class Other:
    pass


shape = Shape("round")
square = Square("square")
other = Other()
print(getattr(shape, "name"), getattr(square, "size") * 2, getattr(square, "area"), getattr(square, "sides"))
print(getattr(shape, "grown")(2.0), getattr(shape, "name", "nobody"), getattr(shape, "colour", "none"))
print(getattr(shape, "colour", None) is None, getattr(other, "x", [1, 2]))
setattr(shape, "name", "circle")
setattr(square, "size", getattr(shape, "size") + 1.0)
print(shape.name, square.size, hasattr(shape, "area"), hasattr(shape, "grown"), hasattr(shape, "colour"))
if hasattr(square, "sides"):
    print("it has", square.sides, "sides")
print(issubclass(Square, Shape), issubclass(Shape, Square), issubclass(Square, (Other, Shape)), issubclass(Shape, Shape))
print(issubclass(ValueError, Exception), issubclass(KeyError, (OSError, LookupError)))


def loud() -> Other:
    print("made")
    return Other()


print(getattr(loud(), "x", 5), hasattr(loud(), "x"), getattr(Shape("a"), "name"), getattr(Shape("a"), "x", None))
shapes: list[Shape] = [shape, square, shape]
seen: set[int] = set()
for one in shapes:
    print(one.name, id(one) in seen)
    seen.add(id(one))
print(len(seen), id(shapes) == id(shapes), id(shape) == id(square), id([1]) != id(shapes))
print(str(b"caf\xc3\xa9", "utf-8"), str(b"a\xff", encoding="ascii", errors="replace"), str(bytearray(b"xyz"), "ascii"))


def describe(shape: Shape) -> str:
    return f"{getattr(shape, 'name')} {getattr(shape, 'weight', 0)} {hasattr(shape, 'sides')}"


print(describe(square), [describe(one) for one in shapes])
