"""Finding the smallest by a `key` where there is nothing."""


def f(xs: list[int]) -> int:
    return min(xs, key=lambda x: -x)


print(f([4, 5]))
print(f([]))
