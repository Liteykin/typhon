"""Many small objects that are made, changed, compared and thrown away."""


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def moved(self, other: "Point") -> "Point":
        x, y = self.x, self.y
        assert -1_000_000_000_000 <= x <= 1_000_000_000_000 and -1_000_000_000_000 <= y <= 1_000_000_000_000
        right, down = other.x, other.y
        assert -1_000_000_000_000 <= right <= 1_000_000_000_000 and -1_000_000_000_000 <= down <= 1_000_000_000_000
        return Point(x + right, y + down)


def main() -> None:
    points = [Point(i, i * 7 % 1000) for i in range(50_000)]
    by = Point(3, -1)
    for _ in range(40):
        points = [point.moved(by) for point in points]
        for point in points:
            if point.y < 0:
                point.y = max(point.y, -1000) + 1000
    total = 0
    for point in points:
        x, y = point.x, point.y
        assert -100_000 <= x <= 100_000 and -100_000 <= y <= 100_000
        total += x * 3 + y
    print(total)


main()
