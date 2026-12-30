"""Operators of classes below built-in types that do something of their own, and then what `super()` does."""

from collections.abc import Iterator
from typing import Self

seen: list[str] = []


class Items(list[int]):
    def __eq__(self, other: object) -> bool:
        seen.append("eq")
        return isinstance(other, Items) and super().__eq__(other)

    def __lt__(self, other: list[int]) -> bool:
        seen.append("lt")
        return super().__lt__(other)

    def __gt__(self, other: list[int]) -> bool:
        seen.append("gt")
        return super().__gt__(other)

    def __le__(self, other: list[int]) -> bool:
        seen.append("le")
        return super().__le__(other)

    def __ge__(self, other: list[int]) -> bool:
        seen.append("ge")
        return super().__ge__(other)

    def __iter__(self) -> Iterator[int]:
        seen.append("iter")
        return super().__iter__()

    def __reversed__(self) -> Iterator[int]:
        seen.append("reversed")
        return super().__reversed__()

    def __delitem__(self, index: int) -> None:
        seen.append("del")
        super().__delitem__(index)

    def __add__(self, other: list[int]) -> list[int]:
        seen.append("add")
        return super().__add__(other)

    def __mul__(self, count: int) -> list[int]:
        seen.append("mul")
        return super().__mul__(count)

    def __rmul__(self, count: int) -> list[int]:
        seen.append("rmul")
        return super().__rmul__(count)


class Marks(set[str]):
    def __eq__(self, other: object) -> bool:
        seen.append("eq")
        return isinstance(other, Marks) and super().__eq__(other)

    def __lt__(self, other: set[str]) -> bool:
        seen.append("lt")
        return super().__lt__(other)

    def __gt__(self, other: set[str]) -> bool:
        seen.append("gt")
        return super().__gt__(other)

    def __le__(self, other: set[str]) -> bool:
        seen.append("le")
        return super().__le__(other)

    def __ge__(self, other: set[str]) -> bool:
        seen.append("ge")
        return super().__ge__(other)

    def __iter__(self) -> Iterator[str]:
        seen.append("iter")
        return super().__iter__()

    def __ior__(self, other: set[str]) -> Self:
        seen.append("ior")
        super().__ior__(other)
        return self

    def __iand__(self, other: set[str]) -> Self:
        seen.append("iand")
        super().__iand__(other)
        return self

    def __isub__(self, other: set[str]) -> Self:
        seen.append("isub")
        super().__isub__(other)
        return self

    def __ixor__(self, other: set[str]) -> Self:
        seen.append("ixor")
        super().__ixor__(other)
        return self


class Table(dict[str, int]):
    def __eq__(self, other: object) -> bool:
        seen.append("eq")
        return isinstance(other, Table) and super().__eq__(other)

    def __iter__(self) -> Iterator[str]:
        seen.append("iter")
        return super().__iter__()

    def __reversed__(self) -> Iterator[str]:
        seen.append("reversed")
        return super().__reversed__()

    def __or__(self, other: dict[str, int]) -> dict[str, int]:
        seen.append("or")
        return super().__or__(other)

    def __ror__(self, other: dict[str, int]) -> dict[str, int]:
        seen.append("ror")
        return super().__ror__(other)

    def __ior__(self, other: dict[str, int]) -> Self:
        seen.append("ior")
        super().__ior__(other)
        return self


def shown() -> str:
    text = " ".join(seen)
    seen.clear()
    return text


a, b = Items([3, 1, 2]), Items([3, 1, 4])
print(a == b, a < b, a > b, a <= b, a >= b, shown())
print([x + 1 for x in a], list(reversed(a)), a + [9], a * 2, 2 * a, shown())
del a[0]
print(a, len(a), 1 in a, shown())

m, n = Marks({"x"}), Marks({"x", "y"})
print(m == n, m < n, m > n, m <= n, m >= n, len(n), sorted(n), shown())
m |= {"z"}
m &= {"z", "q"}
print(sorted(m), shown())
m ^= {"z", "w"}
m -= {"w"}
print(sorted(m), len(m), shown())

t, u = Table({"a": 1}), Table(a=1, b=2)
print(t == u, [key for key in u], list(reversed(u)), t | {"c": 3}, {"c": 4} | t, shown())
t |= {"d": 5}
print(t, len(t), "d" in t, shown())
