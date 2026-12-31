"""`NotImplemented` leaves a comparison to the other side, but nobody can test it like a bool."""

import sys

n = len(sys.argv)


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Point):
            return NotImplemented
        return self.x == other.x


class First(Point):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other) and isinstance(other, First)


class Last(Point):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Last) and super().__eq__(other)


class Alone(Point):
    def __eq__(self, other: object) -> bool:
        return not super().__eq__(other)


class Either(Point):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other) or isinstance(other, str)


class Choice(Point):
    def __eq__(self, other: object) -> bool:
        return True if super().__eq__(other) else False


class Handed(Point):
    def __eq__(self, other: object) -> bool:
        return super().__eq__(other)


type Other = Point | str | tuple[int, str] | list[int] | None


def ways(a: Other, b: Other) -> None:
    for way in range(6):
        try:
            match way:
                case 0:
                    answer = a == b
                case 1:
                    answer = b == a
                case 2:
                    answer = a != b
                case 3:
                    answer = a in [b]
                case 4:
                    answer = a in (b, 1)
                case _:
                    answer = (a, 1) == (b, 1)
            print(answer, end=" ")
        except TypeError as error:
            print(error, end="; ")
    print()


others: list[Other] = [Point(n), Point(n + 1), "a", (n, "a"), [n], None]
for point in [First(n), Last(n), Alone(n), Choice(n), Handed(n)]:
    print(type(point).__name__)
    for other in others:
        ways(point, other)
    ways(point, point)


def direct(a: Point | str | None, b: Point | str | None) -> None:
    try:
        print(a == b, a in (b, 1))
    except TypeError as error:
        print(error)


for text_or_point in (Either(n), Point(n), Point(n + 1), "a", None):
    direct(Either(n), text_or_point)
