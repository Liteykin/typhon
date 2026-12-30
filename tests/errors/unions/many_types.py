"""A message about many types only names some of them."""


class A:
    pass


class B:
    pass


class C:
    pass


class D:
    pass


def f(x: A | B | C | D | int | str | bytes | list[int] | None) -> int:
    return x


def g(x: A | B | C | D | int | str | bytes | list[int] | None) -> None:
    if isinstance(x, int):
        return
    x.go()
    x + 1
