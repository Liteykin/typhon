"""Many names for types, of each kind, and functions that take what they stand for."""

from typing import NewType, TypeAlias

total = 0


# Repeated:
Number_0 = int
Rows_0 = list[int]
Table_0: TypeAlias = dict[str, list[int]]
type Pair_0[T] = tuple[T, T]
Key_0 = NewType("Key_0", int)


def add_0(number: Number_0, rows: Rows_0, table: Table_0, pair: Pair_0[int], key: Key_0) -> Number_0:
    rows.append(number)
    table["rows"] = rows
    return len(table["rows"]) + pair[1] + key


total += add_0(3, [1, 2], {}, (4, 0), Key_0(5))
# Once:
print(total)
