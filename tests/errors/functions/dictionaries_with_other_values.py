"""A dictionary for arguments has one type for all of its values, and names that nobody knows."""

from collections.abc import Sequence


def show(name: str, count: int = 1) -> None:
    print(name, count)


def total(xs: Sequence[int], start: int = 0) -> int:
    return sum(xs) + start


words = {"count": "x"}
numbers = {"start": 1}
show("a", **words)
show("a", **words, count=5)
print(total([1], **numbers), total(**{"xs": [1]}))
print(sum([1], 5, start=6), sorted([1], None, key=None))
