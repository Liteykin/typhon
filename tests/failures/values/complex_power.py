"""A power of a complex number that is too large."""


def power(z: complex, by: int) -> complex:
    return z**by


for by in [2, 1000, 5000]:
    print(power(1 + 1j, by))
