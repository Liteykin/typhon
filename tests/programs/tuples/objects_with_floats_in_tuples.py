"""Small objects with a float that go in and out of tuples, lists and dictionaries."""


class Point:
    def __init__(self, x: float, count: int) -> None:
        self.x = x
        self.count = count


class Named(Point): ...


def step(point: Point, seen: list[Point], pair: tuple[Point, int], places: dict[str, Point]) -> tuple[Point, int]:
    point.count += 1
    seen.append(point)
    places["last"] = point
    return point, pair[1] + 1


seen: list[Point] = []
places: dict[str, Point] = {}
point, number = step(Named(1.5, 2), seen, (Point(2.5, 2), 3), places)
print(point.x, point.count, number, seen[0] is point, places["last"] is point)
