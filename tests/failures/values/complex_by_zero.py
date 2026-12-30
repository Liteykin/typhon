"""A complex number divided by zero."""


def turned(z: complex, by: complex) -> complex:
    return z / by


for by in [1j, 2 + 0j, 0j]:
    print(turned(1 + 1j, by))
