"""`Final` for variables of modules, objects, functions and loops."""

from typing import Final
import typing

LIMIT: Final = 3


class A:
    def __init__(self) -> None:
        self.x: Final = LIMIT


def f() -> int:
    total: Final = 3
    for i in range(2):
        square: typing.Final[int] = i * i
        print(square)
    return total


def g() -> int:
    total = 1
    total += 1
    return total


print(f(), g(), A().x, LIMIT)
