"""A program whose only use of `itertools` is `chain.from_iterable`."""

from itertools import chain

print(list(chain.from_iterable([[1, 2], [3]])))
