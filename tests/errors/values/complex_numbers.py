"""What complex numbers can't do."""

import cmath

z = 3 + 4j
print(z < 2, sorted([z, 1j]), max(z, 1j))
print(z // 2, z % 2, int(z), round(z))
z.real = 1.0
print(cmath.sqrt("4"))
print(complex("1", 2), [1, 2][z])
print(1j / 0, 2j ** 5000)


def turn(z: complex) -> complex:
    return z * 1j


print(turn(1), (-8.0) ** 0.5)
