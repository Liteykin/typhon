"""A comprehension whose variable has the name of a module."""

import math

print([math for math in range(3)])
math.pi = 5
