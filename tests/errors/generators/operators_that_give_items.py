"""An `__add__` that is a generator."""

from collections.abc import Iterator


class Lines:
    def __init__(self) -> None:
        self.rows: list[list[int]] = [[1, 2], [3]]

    @property
    def first(self) -> Iterator[int]:
        return iter(self.rows[0])

    def __call__(self, at: int) -> Iterator[int]:
        yield from self.rows[at]

    def __add__(self, other: int) -> Iterator[int]:
        yield other


lines = Lines()
for x in lines + 3:
    print(x)
