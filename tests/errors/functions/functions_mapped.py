"""`map` and `filter` with too few lists, and a function that changes in the loop."""

from collections.abc import Callable

print(list(map(lambda a, b: a + b, [1, 2])))


def loop(f: Callable[[int], int]) -> None:
    for x in map(f, [1, 2]):
        f = abs
        print(x)


loop(abs)
print(list(map([abs][0], [1])))
print(list(filter(abs)))
late = [lambda: i for i in range(3)]
