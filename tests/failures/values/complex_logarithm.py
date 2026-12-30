"""The logarithm of zero."""

import cmath

for z in [1j, -1 + 0j, 0j]:
    print(cmath.log(z))
