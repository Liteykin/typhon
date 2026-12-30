"""Names that Python has and Typhon doesn't, or that mean nothing at their place."""

from typing import TypeVar

T = TypeVar("T")


def first[K](x: K) -> K:
    return x


def second(x: int) -> None:
    y = K
    z = T


print(eval("1"), exec("x = 1"), globals(), compile("1", "a", "eval"))
f = issubclass
print(1 if len("a") else exit())
try:
    print(int("a"))
except ValueError as error:
    pass
print(error)


class Outer:
    class Inner:
        pass


print(Inner())
