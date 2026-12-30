"""`@overload` for `__mul__`, `__getitem__` and methods of generic classes."""

from __future__ import annotations

import typing as t
from collections.abc import Callable, Iterable
from typing import overload


class Vector:
    def __init__(self, x: float, y: float) -> None:
        self.x = x
        self.y = y

    @overload
    def __mul__(self, other: float) -> Vector: ...

    @overload
    def __mul__(self, other: Vector) -> float: ...

    def __mul__(self, other: float | Vector) -> Vector | float:
        if isinstance(other, Vector):
            return self.x * other.x + self.y * other.y
        return Vector(self.x * other, self.y * other)

    def __repr__(self) -> str:
        return f"<{self.x} {self.y}>"


class Store[K, V]:
    def __init__(self) -> None:
        self.data: dict[K, V] = {}

    def put(self, key: K, value: V) -> None:
        self.data[key] = value

    @overload
    def get(self, key: K) -> V | None: ...

    @overload
    def get(self, key: K, default: V) -> V: ...

    def get(self, key: K, default: V | None = None) -> V | None:
        if key in self.data:
            return self.data[key]
        return default

    @overload
    def each(self) -> list[V]: ...

    @overload
    def each[R](self, change: Callable[[V], R]) -> list[R]: ...

    def each[R](self, change: Callable[[V], R] | None = None) -> list[V] | list[R]:
        if change is None:
            return list(self.data.values())
        return [change(v) for v in self.data.values()]


class Matrix:
    def __init__(self, rows: list[list[float]]) -> None:
        self.rows = rows

    @t.overload
    def __matmul__(self, other: Matrix) -> Matrix: ...

    @t.overload
    def __matmul__(self, other: list[float]) -> list[float]: ...

    def __matmul__(self, other: Matrix | list[float]) -> Matrix | list[float]:
        if isinstance(other, Matrix):
            columns = list(zip(*other.rows))
            return Matrix([[sum(a * b for a, b in zip(row, column)) for column in columns] for row in self.rows])
        return [sum(a * b for a, b in zip(row, other)) for row in self.rows]

    @overload
    def __getitem__(self, key: int) -> list[float]: ...

    @overload
    def __getitem__(self, key: tuple[int, int]) -> float: ...

    def __getitem__(self, key: int | tuple[int, int]) -> list[float] | float:
        if isinstance(key, tuple):
            row, column = key
            return self.rows[row][column]
        return self.rows[key]


@overload
def largest(values: Iterable[int]) -> int: ...


@overload
def largest(values: Iterable[str], *, key: Callable[[str], int]) -> str: ...


def largest(values, *, key=None):
    if key is not None:
        return max(values, key=key)
    return max(values)


@overload
def factorial(n: int) -> int: ...


@overload
def factorial(n: str) -> str: ...


def factorial(n: int | str) -> int | str:
    if isinstance(n, str):
        return str(factorial(int(n)))
    return 1 if n < 2 else n * factorial(n - 1)


a, b = Vector(1.0, 2.0), Vector(3.0, 4.0)
print(a * 2.0, a * b, (a * 2.0) * b)
store: Store[str, int] = Store()
store.put("a", 1)
print(store.get("a"), store.get("b"), store.get("b", 7) + 1, store.each(), store.each(str), store.each(lambda v: v / 2))
m = Matrix([[1.0, 2.0], [3.0, 4.0]])
print((m @ m).rows, m @ [1.0, 1.0], m[1], m[1, 0], m[0][1])
print(largest([3, 9, 2]), largest(["aaa", "b"], key=len), largest(n * n for n in range(4)))
print(factorial(5), factorial("20"), len(factorial("6")))
