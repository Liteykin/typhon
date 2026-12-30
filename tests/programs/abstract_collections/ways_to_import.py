"""`collections.abc` under all of its names."""

import collections.abc
import typing
from collections import abc
from collections.abc import Generator, Iterable, Iterator, Sequence


def count(n: int) -> Iterator[int]:
    for i in range(n):
        yield i


class Feed:
    def __init__(self, items: Iterable[int]) -> None:
        self.items = items

    def show(self) -> None:
        print([item * 2 for item in self.items])


Feed([1, 2]).show()
Feed(count(3)).show()
Feed(range(2)).show()
Feed(iter((4, 5))).show()


def total(costs: abc.Mapping[str, int], names: collections.abc.Sequence[str], more: typing.Mapping[str, int]) -> int:
    return sum(costs[name] for name in names) + len(more) + isinstance(costs, abc.Mapping)


print(total({"a": 1, "b": 2}, ["a", "b"], {}))


class Box(abc.Sized, collections.abc.Container[int]):
    def __len__(self) -> int:
        return 3

    def __contains__(self, item: object) -> bool:
        return item == 7


def size(x: abc.Sized) -> int:
    return len(x) * 10


def whole(x: typing.SupportsInt) -> int:
    return int(x) + 1


def near(x: typing.SupportsFloat) -> float:
    return float(x) / 2


def positive(x: typing.SupportsAbs[int]) -> int:
    return abs(x)


print(size([1, 2]), size("abc"), size({"a": 1}), size(Box()), 7 in Box(), isinstance(Box(), abc.Sized))
print(whole(2.7), whole(5), near(3), near(4.5), positive(-3))
