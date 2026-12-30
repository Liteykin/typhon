"""Operators, `__len__`, `__str__` and `__eq__`, also reflected ones and those of a class above."""

from dataclasses import dataclass


@dataclass
class P:
    x: int
    y: int

    def __add__(self, o: "P") -> "P":
        return P(self.x + o.x, self.y + o.y)

    def __lt__(self, o: "P") -> bool:
        return (self.x, self.y) < (o.x, o.y)


@dataclass
class Q:
    x: int

    def __eq__(self, other: object) -> bool:
        print("Q.__eq__")
        return isinstance(other, Q) and self.x % 10 == other.x % 10

    def __repr__(self) -> str:
        return f"Q<{self.x}>"


class Expr:
    def __init__(self) -> None:
        pass

    def __str__(self) -> str:
        return "?"

    def __len__(self) -> int:
        return 0

    def __add__(self, other: "Expr") -> "Expr":
        return Add(self, other)


class Num(Expr):
    def __init__(self, value: int) -> None:
        self.value = value

    def __str__(self) -> str:
        return str(self.value)

    def __len__(self) -> int:
        return 1


class Add(Expr):
    def __init__(self, left: Expr, right: Expr) -> None:
        self.left = left
        self.right = right

    def __str__(self) -> str:
        return f"({self.left} + {self.right})"

    def __len__(self) -> int:
        return len(self.left) + len(self.right)


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        print("A.__eq__", self.n)
        if isinstance(other, A):
            return self.n == other.n
        return NotImplemented

    def __gt__(self, other: "A") -> bool:
        print("A.__gt__", self.n)
        return self.n > other.n

    def __lt__(self, other: "A") -> bool:
        print("A.__lt__", self.n)
        return self.n < other.n


class B(A):
    def __eq__(self, other: object) -> bool:
        print("B.__eq__", self.n)
        if isinstance(other, B):
            return self.n == other.n
        return NotImplemented

    def __lt__(self, other: A) -> bool:
        print("B.__lt__", self.n)
        return self.n < other.n


class Node:
    def __init__(self, value: int, next: "Node | None") -> None:
        self.value = value
        self.next = next

    def __str__(self) -> str:
        return f"{self.value} -> {self.next}"

    def __bool__(self) -> bool:
        return self.value > 0


def pick(items: list[A], i: int) -> A:
    return items[i]


p, q = P(1, 2), P(3, 4)
print(p + q, p < q, p > q, p == q, p != q)
p += q
print(p)
print(Q(1) == Q(11), Q(1) != Q(12), Q(5))
e = Num(1) + Num(2) + Num(3)
print(e, len(e), str(e), f"{e!s:>20}")
all_: list[A] = [A(1), B(1), A(2), B(2)]
for i in range(4):
    for j in range(4):
        x, y = pick(all_, i), pick(all_, j)
        print(i, j, x == y, x != y, x < y, x > y)
print(A(1) == B(1))
print(B(1) == A(1))
n = Node(1, Node(0, Node(3, None)))
print(n)
at: Node | None = n
while at:
    print("at", at.value)
    at = at.next
print("stopped", at)
if at is not None and not at:
    print("an empty node")
