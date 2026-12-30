"""A variable that is read right after its `del`."""


def f(n: int) -> int:
    del n
    return n


print(f(1))
