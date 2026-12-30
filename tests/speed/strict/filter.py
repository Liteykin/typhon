"""A comprehension that takes some items of a list."""


def run(size: int, rounds: int) -> int:
    assert size <= 1_000_000_000 and rounds <= 1_000_000
    xs = [i * 7 % 1000 for i in range(size)]
    total = 0
    for limit in range(rounds):
        small = [x * 2 for x in xs if 0 <= x < limit]
        last = small[-1] if small else 0
        assert 0 <= last <= 1_000_000 and total <= 1_000_000_000_000
        total += len(small) + last
    return total


print(run(100_000, 300))
