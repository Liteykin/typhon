"""Generators in variables that divide by zero, caught and not caught, also below others."""

from collections.abc import Iterator


def shares(total: int, among: list[int]) -> Iterator[int]:
    for count in among:
        yield total // count


class Tree:
    def __init__(self, value: int, below: "list[Tree]") -> None:
        self.value = value
        self.below = below

    def __iter__(self) -> Iterator[int]:
        yield 100 // self.value
        for tree in self.below:
            yield from tree


found = shares(10, [1, 2, 0, 4])
print(next(found), next(found))
try:
    print(next(found))
except ZeroDivisionError as error:
    print("one", error)
print(next(found, -1))
for value in Tree(1, [Tree(2, []), Tree(5, [Tree(0, [])])]):
    print(value)
