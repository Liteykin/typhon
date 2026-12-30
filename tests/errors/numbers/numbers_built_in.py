"""Wrong arguments for `pow`, `divmod` and `index`."""

from collections.abc import Callable

table: list[Callable[[int, int], int]] = []
print(pow(2, -1))
print(divmod(5, 0))
print(pow(2.5, 1, 3))
print(divmod(1))
print([1, 2].index(1, "0"), [1].index())
table.append(pow)
