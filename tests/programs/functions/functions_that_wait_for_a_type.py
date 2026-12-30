"""A `lambda` in a list, a tuple or a dictionary gets its types from the function that takes the whole."""

from collections.abc import Callable


def run(steps: list[Callable[[int], int]]) -> int:
    return sum(step(2) for step in steps)


def use(pair: tuple[Callable[[int], int], int]) -> int:
    return pair[0](pair[1])


def look(table: dict[str, Callable[[int], int]]) -> int:
    return table["square"](4)


def deep(rows: list[list[Callable[[int], int]]]) -> int:
    return rows[0][0](9)


steps = [lambda x: x + 1, lambda x: x * 3]
print(run(steps))
both = (lambda x: x - 1, 5)
print(use(both))
table = {"square": lambda x: x * x}
print(look(table))
rows = [[lambda x: x]]
print(deep(rows))
