"""`yield from` something whose items aren't of the type that the function promises."""

from collections.abc import Iterator


def words() -> Iterator[str]:
    yield "a"


def numbers() -> Iterator[int]:
    yield from words()


def more() -> Iterator[int]:
    yield from ["a"]
    yield from (x for x in "ab")


print(list(numbers()), list(more()))
