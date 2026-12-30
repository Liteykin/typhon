"""An `Any` where its use depends on what it is."""

from typing import Any


class A:
    pass


def f(x: Any, y: Any | A, z: Any | list[int]) -> None:
    x[1:2] = [5]
    del x[1:2]
    print(y + 1, z + 1)
    y[0] = 1
