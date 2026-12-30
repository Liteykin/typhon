"""A parameter that is a class or a number."""


class A:
    pass


def f(x: int | type[A] | None) -> None:
    print(x)


f(A)
