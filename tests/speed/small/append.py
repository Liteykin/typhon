"""Fills an empty list again and again."""


def run(size: int, rounds: int) -> int:
    total = 0
    for i in range(rounds):
        xs: list[int] = []
        for x in range(size):
            xs.append(x ^ i)
        total += xs[-1] + len(xs)
    return total


print(run(1_000, 50_000))
