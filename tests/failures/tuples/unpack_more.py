"""`a, b = xs` with three items."""


def f(xs: list[int]) -> int:
    a, b = xs
    return a + b


for count in [2, 3]:
    print(f([1] * count))
