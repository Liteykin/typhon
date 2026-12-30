"""`sys.stdout` and `operator.call` in ways that nobody can follow before the program runs."""

import io
import operator
import sys
import warnings
from collections.abc import Iterator
from operator import call

sys.stdout = other = io.StringIO()
print(call())
print(call)


def each() -> Iterator[int]:
    warnings.warn("careful", stacklevel=2)
    yield 1


print(list(each()))
