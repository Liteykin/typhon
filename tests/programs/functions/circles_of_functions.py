"""Functions that capture nothing are part of the program, and have no owners to count."""

from collections.abc import Callable


class Acting:
    def __init__(self, act: Callable[[], int]) -> None:
        self.act = act
        self.other: Acting | None = None


def acting(count: int) -> int:
    total = 0
    for _ in range(count):
        one = Acting(lambda: 1)
        two = Acting(lambda: one.act() + 1)
        one.other = two
        two.other = one
        total += one.act() + two.act()
    return total


print(acting(20000))
