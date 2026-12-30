"""Products of complex numbers with parts that are infinite, too large, zero with a sign, or no number."""

import math

inf, nan = math.inf, math.nan
parts = [inf, -inf, nan, 0.0, -0.0, 1.0, -2.0, 1e308]
numbers = [complex(real, imag) for real in parts for imag in parts]
for a in numbers:
    print(a, *[a * b for b in numbers])
print(sum([1 + 2j, 1e100 + 1j, -1e100 + 0.5j]), sum([complex(inf, 1), complex(1, nan)]))
