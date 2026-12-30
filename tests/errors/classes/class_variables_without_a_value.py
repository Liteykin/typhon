"""A `ClassVar` that nobody sets."""

from typing import ClassVar


class Unit:
    zero: ClassVar["Unit"]

    def __init__(self, x: int) -> None:
        self.x = x


def f() -> int:
    return Unit.zero.x


print(Unit.zero.x)
