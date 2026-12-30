"""Generators and `map` over other generators, as arguments of a function that adds them up."""

from collections.abc import Callable, Iterable


def make() -> Callable[[int], int]:
    print("make")
    return lambda n: n + 1


def total(items: Iterable[int]) -> int:
    result = 0
    for item in items:
        result += item
    return result


def pick(items: Iterable[int] | None) -> int:
    for item in items or []:
        return item
    return 0


rows = [1, 2, 3]
print(total(map(make(), rows)))
print(total(int(x) for x in "123"))
print(total(len(line) for line in ["a", "bc"]))
print(total(n for row in [[1, 2], [3]] for n in row))
print(total(rows.pop() for _ in range(2)), rows)
x = 5
print(total(x * y for y in range(3)), x)
data = {"a": 1, "b": 2}
print(total(v for v in data.values()), total(data.values()))
