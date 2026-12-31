"""`reversed` with a value of one of several types, which can give something else than a loop does."""

from collections.abc import Iterator


class Own:
    def __reversed__(self) -> Iterator[str]:
        yield "own"


class Both:
    def __iter__(self) -> Iterator[int]:
        yield 1

    def __reversed__(self) -> Iterator[str]:
        yield "back"


class Table(dict[str, int]):
    def __reversed__(self) -> Iterator[str]:
        return iter(["table"])


def show(x: Own | list[int] | range | Both | Table) -> None:
    print(list(reversed(x)))
    for item in reversed(x):
        print(item)


for x in [Own(), [1, 2], range(3), Both(), Table(a=1)]:
    show(x)
