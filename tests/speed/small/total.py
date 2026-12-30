"""Adds up a list."""


def total(xs: list[int]) -> int:
    result = 0
    for x in xs:
        result += x
    return result


def run(size: int, rounds: int) -> int:
    xs = [i % 100 for i in range(size)]
    result = 0
    for i in range(rounds):
        xs[i % size] += 1
        result += total(xs)
    return result


print(run(10_000, 10_000))
