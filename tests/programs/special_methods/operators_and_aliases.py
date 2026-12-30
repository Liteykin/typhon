"""`@`, `__rmul__ = __mul__` and `__str__ = __repr__`, and methods that return `self`."""


class Matrix:
    def __init__(self, rows: list[list[float]]) -> None:
        self.rows = rows

    def __matmul__(self, other: "Matrix") -> "Matrix":
        width = len(other.rows[0])
        return Matrix(
            [[sum(row[k] * other.rows[k][j] for k in range(len(row))) for j in range(width)] for row in self.rows]
        )

    def __imatmul__(self, other: "Matrix") -> "Matrix":
        self.rows = (self @ other).rows
        return self

    def __mul__(self, by: float) -> "Matrix":
        return Matrix([[x * by for x in row] for row in self.rows])

    __rmul__ = __mul__

    def __repr__(self) -> str:
        return f"Matrix({self.rows})"

    __str__ = __repr__


class Vector:
    def __init__(self, *xs: float) -> None:
        self.xs = xs

    def __rmatmul__(self, m: list[list[float]]) -> "Vector":
        return Vector(*[sum(a * b for a, b in zip(row, self.xs)) for row in m])

    def length(self) -> int:
        return len(self.xs)

    size = length

    def __len__(self) -> int:
        return 2 * len(self.xs)

    @property
    def first(self) -> float:
        return self.xs[0]

    head = first

    @staticmethod
    def make(n: int) -> "Vector":
        return Vector(*[float(i) for i in range(n)])

    create = make


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> "Stack[T]":
        self.items.append(item)
        return self

    __lshift__ = push
    append = push


class Loud(Vector):
    def length(self) -> int:
        return 100


a = Matrix([[1.0, 2.0], [3.0, 4.0]])
b = Matrix([[0.0, 1.0], [1.0, 0.0]])
print(a @ b, a @ b @ a * 2.0, 0.5 * a)
a @= b
print(str(a), a)
print((a.rows @ Vector(1.0, 2.0)).xs)
v = Vector(1.0, 2.0, 3.0)
print(v.size(), len(v), v.head, Vector.create(3).xs, Loud(1.0).size(), Loud(1.0).length())
s = Stack[int]()
(s << 1 << 2).append(3)
print(s.items)
