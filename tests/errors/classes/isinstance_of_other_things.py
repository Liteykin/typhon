"""`isinstance` with classes that only the running program knows."""


class A:
    pass


class Box[T]:
    def __init__(self, x: T) -> None:
        self.x = x


def is_one(value: A | int, other: object, kind: type[A]) -> bool:
    return isinstance(value, kind)


def is_other(value: object, kind: type[object]) -> bool:
    return isinstance(value, kind)


print(is_one(A(), A(), A), is_other(5, A), isinstance(5, int, str), isinstance(5))
