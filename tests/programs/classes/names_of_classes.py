"""`__name__` of classes, of a second name for one, and of a class in a parameter."""

import sys
from collections import OrderedDict


class A:
    pass


B = A
print(A.__name__, ValueError.__name__, int.__name__)


def f(x: type[A]) -> str:
    return x.__name__


print(f(A))
