"""A `__del__` that lets go of others, in a program that also keeps a generator."""
import sys
from collections.abc import Iterator


class Leaf:
    def __init__(self, number: int) -> None:
        self.number = number


class Owner:
    def __init__(self) -> None:
        self.leaf = Leaf(0)


owner = Owner()


class Last:
    def __init__(self, number: int) -> None:
        self.number = number

    def __del__(self) -> None:
        owner.leaf = Leaf(self.number)


def count(end: int) -> Iterator[int]:
    for number in range(end):
        yield number


def use(number: int) -> int:
    last = Last(number)
    leaf = owner.leaf
    print("before", last.number)
    del last
    new = [Leaf(5), Leaf(6)]
    leaf.number += 1
    return leaf.number * 100 + owner.leaf.number + new[0].number * 10000 + new[1].number * 1000000


numbers = count(3)
print(next(numbers), use(len(sys.argv)), use(22), use(33))
