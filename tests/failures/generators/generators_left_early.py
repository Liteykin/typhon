import asyncio
import sys
from collections.abc import AsyncIterator, Generator, Iterator


def talking(n: int) -> Generator[int, None, None]:
    try:
        for i in range(n):
            yield i
    finally:
        print("closed", n)


class Tree:
    def __init__(self, below: "list[Tree]") -> None:
        self.below = below

    def __iter__(self) -> Iterator[int]:
        try:
            yield len(self.below)
            for tree in self.below:
                yield from tree
        finally:
            print("tree", len(self.below))


def fails(x: int) -> int:
    return 10 // x


def first(tree: Tree) -> int:
    for x in tree:
        return x
    return -1


def deep(tree: Tree) -> None:
    for x in tree:
        if x == 0:
            break
        print(x)


tree = Tree([Tree([]), Tree([Tree([])])])
print(first(tree))
deep(tree)
print(next(talking(4)))
print(next(iter(tree)), next(iter(tree), 5))
for a, b in zip([7, 8, 9], talking(4)):
    print(a, b)
    if a == 8:
        break
for a, b in zip([1], tree):
    print(a, b)
print([x for x in tree if fails(1)])
xs = [1, 0][len(sys.argv) - 1:]
for x in talking(5):
    for y in tree:
        print(x, y, fails(xs[0] - x))
