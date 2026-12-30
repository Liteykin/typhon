"""Adds up 1 / 1, 1 / 2, 1 / 3 and so on."""


def harmonic(n: int) -> float:
    assert n <= 1_000_000_000_000_000_000
    total = 0.0
    for i in range(1, n + 1):
        total += 1.0 / float(i)
    return total


print(harmonic(20_000_000))
