"""An argument with a name that is there twice, for functions of Python and for those that take any name."""


def options(**named: int) -> int:
    return len(named)


print(options(a=1, a=2))
print(round(1.5, ndigits=1, ndigits=2))
print(1, 2, sep="-", sep="+")
print(max(1, 2, default=5))
print(max([1], default="a"))
print(min(3, 4, key=5))
