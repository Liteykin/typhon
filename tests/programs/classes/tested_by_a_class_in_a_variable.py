"""`isinstance` with a class that stands in a list or a dictionary."""


class Shape:
    def __init__(self, sides: int) -> None:
        self.sides = sides


class Square(Shape): ...


def test(kinds: list[type[Shape]], shape: Shape) -> None:
    print([kind.__name__ for kind in kinds], [isinstance(shape, kind) for kind in kinds])
    print(isinstance(1, kinds[0]), isinstance("a", kinds[0]), kinds[0](3).sides)


test([Shape, Square], Shape(1))
test([Square, Shape], Square(4))
kinds: dict[str, type[Shape]] = {"shape": Shape, "square": Square}
for name, kind in kinds.items():
    print(name, kind(1).sides, isinstance(kind(2), Square), kind is Shape, kind == Square, issubclass(kind, Shape))
