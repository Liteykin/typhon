"""Properties that can fail."""

import sys
from functools import cached_property


class Data:
    def __init__(self, items: list[int]) -> None:
        self.items = items

    @cached_property
    def count(self) -> int:
        return len(self.items)

    @cached_property
    def first(self) -> int:
        if not self.items:
            raise ValueError("nothing")
        return self.items[0]

    @property
    def size(self) -> int:
        return 1

    @size.deleter
    def size(self) -> None:
        raise ValueError("never")


def main() -> None:
    d = Data([1, 2])
    print(d.count)
    print(d.first)
    del d.count
    del d.size


main()
