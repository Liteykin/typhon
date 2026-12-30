"""Complex numbers: all operators, with infinities and zeros below zero, and what they look like."""

import sys
from dataclasses import dataclass

n = len(sys.argv)
inf = float("inf") * n
nan = inf - inf


class Phase:
    def __init__(self, z: complex) -> None:
        self.z = z

    def __complex__(self) -> complex:
        return self.z * 1j


class Half:
    def __float__(self) -> float:
        return 0.5


@dataclass(frozen=True)
class Wave:
    size: complex
    phase: complex = 1j


def attempt(a: complex, b: complex) -> None:
    for name in ["/", "**", "abs"]:
        try:
            print(name, a / b if name == "/" else a**b if name == "**" else abs(a))
        except (ZeroDivisionError, OverflowError) as error:
            print(name, type(error).__name__, error)


def transform(xs: list[complex]) -> list[complex]:
    """The parts of a signal, with half of the work each time."""
    if len(xs) == 1:
        return xs
    half = len(xs) // 2
    even, odd = transform(xs[::2]), transform(xs[1::2])
    turned = [(-1j) ** (2 * k / half) * odd[k] for k in range(half)]
    return [even[k] + turned[k] for k in range(half)] + [even[k] - turned[k] for k in range(half)]


z = n * (3 + 4j)
w = complex(n, -2.5)
print(z, w, z.real, z.imag, z.conjugate(), abs(z), -z, +z, bool(z), not 0j * n)
print(z + w, z - w, z * w, z / w, z**w, z == w, z != w)
print(z + 1, 1 + z, z - 1, 1 - z, z * 2, 2 * z, z / 2, 2 / z, z**2, 2**z)
print(z + 1.5, 1.5 + z, z - 1.5, 1.5 - z, z * 1.5, 1.5 * z, z / 1.5, 1.5 / z, z**1.5, 1.5**z)
print(z**0, z**1, z**-1, z**-2, z**7, z**101, z**0.5, 0j**0, 0j ** (2 + 0j))
for step in (1, -1, 2.5, 1j, -1j):
    print(z + step, step - z, z * step, step / z, step == 1j, step)

# The parts can be zeros below zero, endless or no number at all.
parts = [0.0, -0.0, 1.0, inf, -inf, nan]
for real in parts:
    print([complex(real, imag) for imag in parts])
    print([complex(real, imag) * (1 - 1j) for imag in parts])
    print([complex(real, imag) / (inf + 1j) for imag in parts])
    print([complex(real, imag) - 0.0 for imag in parts], [0.0 - complex(real, imag) for imag in parts])
attempt(z, 0j)
attempt(0j, -z)
attempt(complex(1e200, 1e200), 2 + 0j)
attempt(complex(1.5e308 * n, 1.5e308), 1 + 0j)

# As texts, and out of them.
print(str(z), repr(w), f"{z} {z!r:>10} {w:.2f} {w:+.3e} {z:g} {z:>12} {z:*^14.1f} {z * 1e6:,}")
print("%s %r" % (z, w), "{} {:.1f}".format(z, w), 1e16j, 1e-5j, complex(1e16, 1e15))
for text in ["1+2j", " (3-4.5j) ", "j", "-J", "1e3", "inf-nanj", "+1_0.5e-1j", "1 + 2j", "", "1+2", "2jj"]:
    try:
        print(complex(text))
    except ValueError as error:
        print(error)
print(complex(3), complex(2.5), complex(1, 2), complex(imag=3), complex(z), complex())
print(complex(Phase(z)), complex(Half()), complex.from_number(n), complex.from_number(Phase(w)), z.__complex__())

# In lists, keys and own classes.
all = [z, w, 1j, 0j, 1 + 0j]
print(all, sorted(all, key=abs), max(all, key=lambda x: x.real), all.index(1j), 3j in all, 1 in all, 2.0 not in all, all.count(1))
print(sum(all), sum(all, 1), sum(all, 0.5), sum(all, 1j), sum([0.1j] * 10))
print({1j, 1 + 0j, 5 + 0j, 1j * n}, {z: "z", 1j: "i"}[3 + 4j], hash(3 + 0j) == hash(3), hash(z), hash(w))
print(Wave(z), Wave(1j) == Wave(1j, 1j), {Wave(1j): 1}[Wave(1j * n)], (1j, 2) == (1j, 2))
print(transform([complex(i) for i in range(8)]))

# A map whose places are complex numbers.
rows = ["#.#", "..#", "#.."]
grid = {x + y * 1j: letter for y, row in enumerate(rows) for x, letter in enumerate(row)}
for place, letter in grid.items():
    print(place, letter, sum(grid.get(place + step, "#") == "." for step in (1, -1, 1j, -1j)))
at = 0j
steps = {"U": -1j, "D": 1j, "L": -1, "R": 1}
for letter in "RRDLLU":
    at += steps[letter]
print(at, at == 0, grid[at])


def kind(x: complex) -> str:
    match x:
        case 0:
            return "nothing"
        case 1j | -1j:
            return "a turn"
        case 1 + 2j:
            return "written out"
        case complex(real=0.0):
            return "above or below"
    return "anything"


print([kind(x) for x in [0j, 1j * n, -1j, 1 + 2j, 3j, z]])
x: complex | None = None
print(x, isinstance(z, complex), type(z), type(z).__name__)
z += 1
z *= 2j
z -= 0.5
z /= 2
z **= 2
print(z)
print(complex(-8.0 * n) ** (1 / 3))
