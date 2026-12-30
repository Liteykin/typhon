"""Properties and attributes of a base, asked through `super()`, also before an object is ready."""


class Shape:
    kind = "shape"

    def __init__(self) -> None:
        self.sides = 1

    def prepare(self) -> None:
        self.ready = True

    @property
    def size(self) -> int:
        return self.sides


class Square(Shape):
    kind = "square"

    def __init__(self) -> None:
        self.before = "nothing"
        super().prepare()
        super().__init__()
        self.sides = 4
        self.width = 5
        self.from_base = super().size

    @property
    def size(self) -> int:
        return super().size + 1

    @property
    def width(self) -> int:
        return self._width

    @width.setter
    def width(self, value: int) -> None:
        self._width = value

    def tell(self) -> str:
        return super().kind + " and " + self.kind


square = Square()
print(square.size, square.from_base, square.width, square.tell())
print(vars(square))
