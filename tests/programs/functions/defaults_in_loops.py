"""A lambda as a default of a function in a loop, next to a := in its body."""

from collections.abc import Callable

for i in range(3):

    def n(p: int = 1, q: Callable[[int], int] = lambda a: a + 1) -> int:
        w = (v := p) + 1
        return q(v) + w

    print(n(), n(i), n(i, lambda b: b * 5))
