"""The ratio of two large numbers is too large for a float."""


def share(n: int, of: int) -> float:
    return n / of


print(share(10**400, 10**100))
print(share(10**400, 10**80))
