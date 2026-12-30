"""Many classes with operators, properties and a text."""

total = 0


# Repeated:
class Point_0:
    def __init__(self, x: int) -> None:
        self.x = x

    def __add__(self, other: "Point_0") -> "Point_0":
        return Point_0(self.x + other.x)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point_0) and self.x == other.x

    def __hash__(self) -> int:
        return hash(self.x)

    def __repr__(self) -> str:
        return f"Point({self.x})"

    @property
    def double(self) -> int:
        return self.x * 2


total += (Point_0(1) + Point_0(2)).double + len(repr([Point_0(3)])) + len({Point_0(1), Point_0(1)})
# Once:
print(total)
