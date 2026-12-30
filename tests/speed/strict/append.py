"""Fills an empty list again and again."""


def run(size: int, rounds: int) -> int:
    assert size <= 1_000_000_000
    total = 0
    for i in range(rounds):
        xs: list[int] = []
        for x in range(size):
            xs.append(x ^ i)
        assert xs
        last = xs[-1]
        assert -1_000_000 <= last <= 1_000_000 and -1_000_000_000_000 <= total <= 1_000_000_000_000
        total += last + len(xs)
    return total


print(run(1_000, 50_000))
