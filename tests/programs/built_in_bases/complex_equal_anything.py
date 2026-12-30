"""What an object below `complex` is equal to in an `Any`."""

from typing import Any


class Z(complex):
    pass


def show(x: Any) -> None:
    print(x == 1, 1 == x, x == 1.0, x == True, x == 1 + 0j, 1 + 0j == x, x == "a", x != 1)


show(Z(1))
show(1 + 0j)


def show2(x: Any, y: Any) -> None:
    print(x == y, y == x, [x] == [y], x in [y])


print(Z(1) == 1, [Z(1)] == [1 + 0j], Z(1) in [1 + 0j], hash(Z(1)) == hash(1))
