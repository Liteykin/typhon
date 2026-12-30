"""A comprehension that takes some items of a list."""


def run(size: int, rounds: int) -> int:
    xs = [i * 7 % 1000 for i in range(size)]
    total = 0
    for limit in range(rounds):
        small = [x * 2 for x in xs if x < limit]
        total += len(small) + (small[-1] if small else 0)
    return total


print(run(100_000, 300))
