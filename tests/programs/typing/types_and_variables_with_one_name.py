"""Variables inside of a function or a comprehension that have the name of a type outside."""

from typing import IO, Literal
import io

Pair = tuple[int, int]


def first(Pair: list[int]) -> int:
    return Pair[0]


def read(text: IO[str], data: IO[bytes]) -> None:
    print(text.read(), data.read())


def nothing(a: Literal[None, 5]) -> None:
    print(a)


pair: Pair = (1, 2)
print(first([1]), [Pair for Pair in range(2)], pair)
read(io.StringIO("a"), io.BytesIO(b"b"))
nothing(5)
