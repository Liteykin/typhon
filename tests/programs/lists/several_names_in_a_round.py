"""A comprehension can take the items of each round apart."""

from collections.abc import Iterator


def totals() -> Iterator[int]:
    kept = (first + second for _, (first, second) in [(1, (2, 3)), (4, (5, 6))])
    yield from kept


pairs = [("a", 1), ("b", 2)]
print(list(totals()), {name: count for name, count in pairs})
swapped = ({count: name} for name, count in pairs)
print(next(swapped), dict((name, count) for name, count in pairs), sum(count for _, count in pairs))
print([{name: count for name, count in pairs} for _ in range(2)])
