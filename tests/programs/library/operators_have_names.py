"""The functions of `operator` have their own names."""

import operator
from collections.abc import Callable


def name(function: Callable[[int, int], int]) -> str:
    return function.__name__


print(name(operator.add), name(operator.mul), name(operator.floordiv))
print(name(operator.pow), name(operator.and_), name(operator.concat))
