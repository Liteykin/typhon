"""Tuples with several types in them, where a function wants an `Iterable`."""

from collections.abc import Iterable


def show[T](xs: Iterable[T]) -> str:
    return "|".join([str(x) for x in xs])


def loop[T](xs: Iterable[T]) -> str:
    out = ""
    for x in xs:
        if isinstance(x, str):
            out += x
        else:
            out += str(x) + "."
    return out


print(show((1, 2)), show((1, "a")), loop((1, "a", 2.5)), loop(("a", 1)))
pair = ("k", 5)
print(show(pair), loop(pair))
