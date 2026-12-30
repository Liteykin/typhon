"""An `int` or an object with `__index__` in the same place, as an index."""

from typing import SupportsIndex


class Weight:
    def __index__(self) -> int:
        return 1


class Other:
    def __index__(self) -> int:
        return 2


def pick(xs: list[str], at: int | Weight) -> str:
    return xs[at]


def pick2(xs: list[str], at: Weight | Other) -> str:
    return xs[at]


print(pick(["a", "b"], 0), pick(["a", "b"], Weight()), pick2(["a", "b", "c"], Weight()), pick2(["a", "b", "c"], Other()))
