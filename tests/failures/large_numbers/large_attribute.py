"""An attribute grows beyond 64 bits until a method raises an exception with its value."""

import sys

one = len(sys.argv)


class Item:
    def __init__(self, size: int) -> None:
        self.size = size

    def grow(self, by: int) -> int:
        self.size *= by
        if self.size > 10**50:
            raise ValueError(f"{self.size} is too large")
        return self.size


items = [Item(3), Item(2**64 * one)]
print([item.grow(7) for item in items])
for item in items:
    for i in range(one, 9):
        item.grow(10**i)
print([item.size for item in items])
