"""`a, b, c = xs` with two items."""


def f(xs: list[int]) -> int:
    a, b, c = xs
    return a + b + c


for count in [3, 2]:
    print(f([1] * count))
