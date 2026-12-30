"""A `__del__` that lets go of others when a circle ends."""
import gc
import sys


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
        self.other: Last | None = None

    def __del__(self) -> None:
        print("end", self.number)
        owner.leaf = Leaf(self.number)


def use(number: int) -> int:
    last = Last(number)
    last.other = last
    del last
    leaf = owner.leaf
    gc.collect()
    new = [Leaf(5), Leaf(6)]
    leaf.number += 1
    return leaf.number * 100 + owner.leaf.number + new[0].number * 10000 + new[1].number * 1000000


n = len(sys.argv)
print(use(n), use(n + 1), use(n + 2))
