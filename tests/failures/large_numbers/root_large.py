"""`math.sqrt` of a number that is too large for a float."""

import math

n = 10**20
print(math.sqrt(n))
print(math.sqrt(n**20))
