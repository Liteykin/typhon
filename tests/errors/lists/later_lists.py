"""The address of a function in a text."""


def double(x: int | str) -> int:
    return 2


xs = [3, 1, 2]
xs[0:1] = [4]
print(double, "{}".format(xs))
