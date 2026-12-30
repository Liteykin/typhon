"""`:=` in a `lambda`."""


def g() -> None:
    z = 5
    print(list(map(lambda n: (z := z + 1), [1, 2])), z)


g()
