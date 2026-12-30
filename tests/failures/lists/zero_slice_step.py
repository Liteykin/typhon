"""`xs[::0]`."""


def f(n: int) -> list[int]:
    return [1, 2, 3][::n]


for n in [2, -1, 0]:
    print(f(n))
