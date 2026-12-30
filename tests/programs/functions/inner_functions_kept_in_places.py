"""An inner function that is kept in a list, a dictionary and an attribute takes its variables along."""

from collections.abc import Callable


def pick(k: int) -> Callable[[int], int]:
    add = lambda x: x + k
    chosen = add if k > 1 else add
    return chosen


table = {"a": pick(1), "b": lambda x: x}
first = table["a"]
print(first(1), [each(5) for each in table.values()])


def outer(k: int) -> int:
    def inner(x: int) -> int:
        return x + k

    same = inner
    several = [inner, same]
    by_number = {1: inner}
    return same(1) + several[0](2) + by_number[1](3) + max(several[1](4), 5)


print(outer(5))


class Keeper:
    def __init__(self, k: int) -> None:
        def inner(x: int) -> int:
            return x + k

        self.f = inner

    def use(self) -> int:
        f = self.f
        return f(1) + self.f(2)


print(Keeper(3).use())
