"""A failed `assert` with a number in place of a text."""


def f(n: int) -> None:
    assert n > 0, n
    print(n)


f(1)
f(-5)
