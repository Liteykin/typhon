"""Finds primes by trying all divisors."""


def is_prime(n: int) -> bool:
    assert n <= 1_000_000_000_000_000_000
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True


def count(limit: int) -> int:
    assert limit <= 1_000_000_000_000_000_000
    found = 0
    for n in range(limit):
        if is_prime(n):
            found += 1
    return found


print(count(300_000))
