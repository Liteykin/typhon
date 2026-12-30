"""`Generator` and `Iterator` without the type of what they give."""

from collections.abc import Generator, Iterator


def numbers() -> Generator:
    yield 1


class Row:
    def __iter__(self) -> Iterator:
        yield 1


rows: Iterator = Row()
print(list(numbers()), list(Row()))
