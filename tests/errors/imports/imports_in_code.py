"""`import` in functions and classes, where the name is used too early or is something else."""

import math


def a() -> float:
    x = math.pi
    import math
    return x


def b(flag: bool) -> float:
    if flag:
        import random
        random.seed(1)
    return random.random()


def c(time: int) -> float:
    import time
    return time.time()


def d() -> None:
    import helpers_that_are_missing


class E:
    import math


def f(flag: bool) -> float:
    if flag:
        from math import sqrt
    else:
        sqrt = abs
    return 1.0


def g(math: int = 1) -> int:
    return math


print(g(math=3), a())
