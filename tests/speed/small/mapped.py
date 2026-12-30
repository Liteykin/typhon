"""`map`, `filter`, `sorted` with a key and `sum`, one after the other."""


def run(xs: list[int], limit: int) -> int:
    small = list(filter(lambda x: x % 1000 < limit, xs))
    squares = list(map(lambda x: x * x % 997, small))
    best = max(squares, key=lambda x: x ^ 341)
    return sum(map(lambda x: x + best, squares)) + len(small)


xs = [i * 7919 % 100_003 for i in range(100_000)]
print(sum(run(xs, limit) for limit in range(5, 1000, 5)))
