"""Finds primes by trying all divisors."""


def is_prime(n: int) -> bool:
    if n < 2:
        return False
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return True


def count(limit: int) -> int:
    found = 0
    for n in range(limit):
        if is_prime(n):
            found += 1
    return found


print(count(300_000))
