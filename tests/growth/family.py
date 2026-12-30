"""Many classes below one, whose method is called without knowing which."""


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def area(self) -> int:
        return 0

    def name(self) -> str:
        return "shape"


shapes: list[Shape] = []


# Repeated:
class Shape_0(Shape):
    def area(self) -> int:
        return self.size + 0


shapes.append(Shape_0(1))
# Once:
print(sum(shape.area() for shape in shapes), len({shape.name() for shape in shapes}))
