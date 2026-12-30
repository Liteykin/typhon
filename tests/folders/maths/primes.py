def is_prime(n: int) -> bool:
    return n > 1 and all(n % k for k in range(2, n))
