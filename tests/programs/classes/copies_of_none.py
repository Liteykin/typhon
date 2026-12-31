"""A copy of `None` is `None`, also where the type says that there can be an object."""

import copy


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def move(self) -> None:
        self.x += 1


def is_missing(x: Point | None) -> bool:
    return copy.copy(x) is None


def is_missing_list(x: list[int] | None) -> bool:
    return copy.copy(x) is None


def is_missing_inside(x: list[int] | None) -> bool:
    return copy.deepcopy(x) is None


def longer(x: list[int] | None) -> list[int] | None:
    y = copy.copy(x)
    if y is None:
        return None
    y.append(1)
    return y


def twice(x: Point | None) -> list[Point | None]:
    y = copy.copy(x)
    if y is not None:
        y.move()
    return [y, y, x]


def copied(points: list[Point | None]) -> list[int | None]:
    found: list[int | None] = []
    last: Point | None = None
    for point in points:
        # What the round before copied goes away here.
        last = copy.copy(point)
        found.append(last.x if last is not None else None)
    return found


def of_several(x: int | str | list[int] | None) -> int | str | list[int] | None:
    return copy.copy(x)


print(is_missing(None), is_missing(Point(1)), is_missing_list(None), is_missing_list([1]))
print(is_missing_inside(None), is_missing_inside([1]))
print(longer(None), longer([4]))
print([point is None for point in twice(None)], [point.x if point is not None else None for point in twice(Point(2))])
print(copied([None, Point(3), None, None, Point(4)]))
print(of_several(None), of_several(5), of_several("a"), of_several([6]))
print(copy.copy(copy.copy(None)), copy.deepcopy([None, None]))
