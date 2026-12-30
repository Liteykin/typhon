"""`min` with a key, of an empty list."""


def f(xs: list[int]) -> int:
    return min(xs, key=lambda x: -x)


for n in range(3):
    print(f([4, 5][n:]))
