"""The sieve of Eratosthenes, a list with a bool for each number."""


def sieve(limit: int) -> int:
    assert limit <= 1_000_000_000
    is_prime = [True] * limit
    count = 0
    for n in range(2, limit):
        if is_prime[n]:
            count += 1
            for multiple in range(n * n, limit, n):
                is_prime[multiple] = False
    return count


print(sieve(10_000_000))
