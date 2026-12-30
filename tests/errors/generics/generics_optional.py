"""`None` and unions where a type parameter has to be found."""

from collections.abc import Iterable


def first[T](xs: Iterable[T]) -> T | None:
    for x in xs:
        return x
    return None


def maybe[T](xs: Iterable[T] | None) -> T | None:
    return None if xs is None else first(xs)


def text(n: int) -> str | None:
    return "xyz" if n > 0 else None


def numbers(n: int) -> list[int] | None:
    return [n, n + 1] if n > 0 else None


def number(n: int) -> int | None:
    return n if n > 0 else None


print(first(text(1)))
print(first(numbers(1)))
print(maybe(number(1)))
print(first(None))
print(maybe(None))
