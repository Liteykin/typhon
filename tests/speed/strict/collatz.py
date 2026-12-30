"""Which number needs the most steps to get to 1 when it is halved, or tripled plus one."""


def steps(n: int) -> int:
    count = 0
    while n != 1:
        assert 0 < n <= 1_000_000_000_000
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


def longest(limit: int) -> int:
    best = 0
    where = 0
    for n in range(1, limit):
        count = steps(n)
        if count > best:
            best = count
            where = n
    return where


print(longest(300_000))
