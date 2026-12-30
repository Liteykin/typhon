"""Exceptions of which only the class counts, next to those that somebody looks at."""


class Mine(LookupError):
    pass


def f(n: int) -> int:
    if n == 1:
        raise Mine("a", 3)
    if n == 2:
        raise KeyError("k")
    return [1, 2][n]


for n in range(5):
    try:
        print(f(n))
    except Mine as error:
        print(type(error).__name__, repr(error))
    except LookupError as error:
        print(type(error).__name__, repr(error), isinstance(error, KeyError))
try:
    print(int("x"))
except Exception as error:
    print(repr(error))
try:
    open("/nowhere/x")
except OSError as error:
    print(repr(error), error.errno)
