"""`del` for attributes of a class, and of an object of a protocol."""


class A:
    x = 1


def f(kind: type[A]) -> None:
    del kind.x


del A.x
