"""An exponential that is too large."""

import cmath

for z in [1j, 700 + 1j, 800 + 1j]:
    print(cmath.exp(z))
