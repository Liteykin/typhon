"""`total_ordering` for a class that has none of the four comparisons."""

from functools import total_ordering


@total_ordering
class Nothing:
    def __init__(self, n: int) -> None:
        self.n = n
