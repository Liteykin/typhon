"""A division whose result nobody uses still fails for a number that is too large."""


def ignored(n: int, by: float) -> int:
    share = n // by
    share = n / 3
    return n * n


print(ignored(2**62, 2.0))
print(ignored(10**310, 2.0))
