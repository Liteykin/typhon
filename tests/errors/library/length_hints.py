"""`length_hint` of what can be several things."""

import operator


def f(x: list[int] | dict[int, int], y: list[int] | None, z: int) -> None:
    print(operator.length_hint(x), operator.length_hint(y), operator.length_hint(z))
    print(operator.length_hint(i for i in x))
