"""Lambdas and methods in lists that want something captured, which isn't set yet."""

from collections.abc import Callable


class Node:
    def __init__(self) -> None:
        self.next: Node | None = None

    def add(self, x: int) -> int:
        return x


late: list[Callable[[], int]] = []
for k in [1, 2]:
    late.append(lambda: other)
    other = k


def total(all: list[Callable[[int], int]]) -> int:
    return sum(f(1) for f in all)


def each(node: Node | None) -> None:
    print(total([lambda a: a + 1, node.add, abs]))
