"""Many small objects that are made, changed, compared and thrown away."""


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def moved(self, other: "Point") -> "Point":
        return Point(self.x + other.x, self.y + other.y)


def main() -> None:
    points = [Point(i, i * 7 % 1000) for i in range(50_000)]
    by = Point(3, -1)
    for _ in range(40):
        points = [point.moved(by) for point in points]
        for point in points:
            if point.y < 0:
                point.y += 1000
    total = 0
    for point in points:
        total += point.x * 3 + point.y
    print(total)


main()
