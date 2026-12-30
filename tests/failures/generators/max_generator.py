"""`max` of a generator that gives nothing."""


def f(xs: list[int]) -> int:
    return max(x for x in xs if x > 3)


print(f([4, 5]))
print(f([1]))
