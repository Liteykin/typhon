"""Adds up a list."""


def total(xs: list[int]) -> int:
    result = 0
    for x in xs:
        assert 0 <= x <= 1_000_000
        result += x
    return result


def run(size: int, rounds: int) -> int:
    assert size > 0
    xs = [i % 100 for i in range(size)]
    result = 0
    for i in range(rounds):
        x = xs[i % size]
        assert x < 1_000_000
        xs[i % size] = x + 1
        found = total(xs)
        assert 0 <= found <= 1_000_000_000_000 and result <= 1_000_000_000_000_000
        result += found
    return result


print(run(10_000, 10_000))
