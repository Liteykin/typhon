"""Protocols with a type parameter that lists, dictionaries and own classes fulfil."""

from typing import Iterator, Protocol


class Rows[T](Protocol):
    def __iter__(self) -> Iterator[T]: ...


class Sizes[T](Protocol):
    def __len__(self) -> int: ...

    def __reversed__(self) -> Iterator[T]: ...


class Holder[T](Protocol):
    value: T


class Five:
    def __init__(self) -> None:
        self.value = 5


def first[T](rows: Rows[T]) -> T:
    for row in rows:
        return row
    raise ValueError("empty")


def last[T](rows: Sizes[T]) -> T:
    for row in reversed(rows):
        return row
    raise ValueError("empty")


def held[T](holder: Holder[T]) -> T:
    return holder.value


print(first([1]) + 1, first({"a": 2}).upper(), last([1, 2]), held(Five()) + 1)
