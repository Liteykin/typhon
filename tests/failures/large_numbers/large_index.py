"""`remove` of a number beyond 64 bits that is no longer in the list."""

import sys

one = len(sys.argv)
powers = [2 ** (i * 9) for i in range(12)]
powers[3] = powers[-1] * one
print(powers, powers.index(2**99))
powers.remove(2**99)
powers.remove(2**99)
powers.remove(2**99)
