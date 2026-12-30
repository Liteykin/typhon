"""Names for types that stand after the functions that use them."""

from typing import TypeAlias


def rows(pair: "Pair") -> "Rows":
    return [pair, (pair[1], pair[0])]


Pair: TypeAlias = tuple[int, int]
Rows: TypeAlias = list["Pair"]

print(rows((1, 2)))
