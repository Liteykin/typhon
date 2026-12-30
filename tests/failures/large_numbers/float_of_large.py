"""A whole number that is too large for a float, in a product with one."""


def half(n: int) -> float:
    return n * 0.5


print(half(10**308))
print(half(10**309))
