"""A text that `timeit` runs has to be code."""

import timeit

print(timeit.timeit("y = 1 +", number=1))
