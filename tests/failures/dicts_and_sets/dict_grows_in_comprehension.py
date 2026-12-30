"""The condition of a comprehension puts something into the dictionary that it goes over."""

d = {1: 2, 5: 6}


def f(n: int) -> bool:
    d[n * 100] = 1
    return True


print([v for v in d.values() if f(v)])
