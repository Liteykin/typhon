"""`map`, `filter`, `sorted` with a key and `sum`, one after the other."""


def near(x: int) -> int:
    assert -1_000_000 <= x <= 1_000_000
    return x


def square(x: int) -> int:
    assert -1_000_000 <= x <= 1_000_000
    return x * x % 997


def run(xs: list[int], limit: int) -> int:
    small = list(filter(lambda x: x % 1000 < limit, xs))
    squares = list(map(square, small))
    best = max(squares, key=lambda x: x ^ 341, default=0)
    assert 0 <= best < 997
    total = 0
    for x in map(lambda x: near(x) + best, squares):
        total += x
    assert 0 <= total <= 1_000_000_000_000
    return total + len(small)


xs = [i * 7919 % 100_003 for i in range(100_000)]
total = 0
for limit in range(5, 1000, 5):
    found = run(xs, limit)
    assert 0 <= found <= 1_000_000_000_000
    total += found
print(total)
