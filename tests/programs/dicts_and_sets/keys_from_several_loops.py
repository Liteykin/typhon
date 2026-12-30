"""Dictionaries from comprehensions with several loops, whose keys have methods of their own."""

import sys

n = len(sys.argv) + 2


class Place:
    def __init__(self, row: int, column: int) -> None:
        self.row = row
        self.column = column

    def __hash__(self) -> int:
        return self.row * 100 + self.column

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Place) and (self.row, self.column) == (other.row, other.column)

    def __repr__(self) -> str:
        return f"{self.row}/{self.column}"


print({Place(row, column): row * column for row in range(n) for column in range(n)})
print(len({Place(row, 1): column for row in range(n) for column in range(n) if row != column}))
print(len({Place(i, j): k for i in range(n) for j in range(i) for k in range(j)}))
