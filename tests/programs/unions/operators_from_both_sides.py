"""Each class of a union does an operator its own way, from the left, from the right and with a sign."""

from collections.abc import Iterator


class Red:
    def __add__(self, number: int) -> str:
        return f"red+{number}"

    def __radd__(self, number: int) -> str:
        return f"{number}+red"

    def __neg__(self) -> str:
        return "-red"

    def __int__(self) -> int:
        return 4

    def __iter__(self) -> Iterator[int]:
        return iter([2, 3])

    def __reversed__(self) -> Iterator[int]:
        return iter([3, 2])


class Blue:
    def __add__(self, number: int) -> str:
        return f"blue+{number}"

    def __radd__(self, number: int) -> str:
        return f"{number}+blue"


def both(color: Red | Blue) -> str:
    return (color + 1) + " " + (2 + color)


def around(items: Red | list[int]) -> list[int]:
    return [item for item in reversed(items)] + [item for item in items]


def negative(value: Red | int) -> str | int:
    return -value


def whole(value: Red | str | float) -> int:
    return int(value)


print(both(Red()), both(Blue()))
print(around(Red()), around([1, 2]))
print(negative(Red()), negative(1))
print(whole(Red()), whole("5"), whole(2.5))
