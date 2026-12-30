"""`from math import *` in a function and in a class."""


def root(x: float) -> float:
    from math import *

    return sqrt(x)


class Circle:
    from math import *


print(root(2.0))
