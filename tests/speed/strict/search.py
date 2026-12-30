"""Looks for numbers in a sorted list by halving it."""


def search(xs: list[int], x: int) -> int:
    low = 0
    high = len(xs)
    while low < high:
        middle = (low + high) // 2
        if xs[middle] < x:
            low = middle + 1
        else:
            high = middle
    return low


def run(size: int, rounds: int) -> int:
    assert 1 <= size <= 1_000_000_000 and rounds <= 1_000_000_000
    xs = [3 * i for i in range(size)]
    total = 0
    for i in range(rounds):
        total += search(xs, i * 7 % (3 * size))
    return total


print(run(100_000, 3_000_000))
