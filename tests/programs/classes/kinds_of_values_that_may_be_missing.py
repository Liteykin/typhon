"""`isinstance` and `type` of a value that can be `None` or one of several."""


class Shape:
    pass


class Square(Shape):
    pass


def kinds(first: int | str | None, second: list[int] | None, third: object) -> None:
    print(isinstance(first, int), isinstance(first, (str, type(None))), first is None, isinstance(second, list))
    print(isinstance(second, dict), isinstance(third, (int, str)))


def shapes(first: Shape | None, second: Square | Shape | int) -> None:
    print(isinstance(first, Square), isinstance(first, Shape), type(first) is Shape)
    print(isinstance(second, Square), isinstance(second, int), type(second) is Square)


kinds(1, None, 1)
kinds("a", [1], None)
kinds(None, [2], "a")
shapes(None, 1)
shapes(Shape(), Square())
shapes(Square(), Shape())
