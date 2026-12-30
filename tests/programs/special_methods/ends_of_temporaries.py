"""When temporary objects go away."""

import sys


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __del__(self) -> None:
        print("  -", self.n)

    def __repr__(self) -> str:
        return f"A({self.n})"

    def __add__(self, other: "A") -> "A":
        return A(self.n + other.n)

    def __lt__(self, other: "A") -> bool:
        return self.n < other.n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, A) and self.n == other.n

    def __hash__(self) -> int:
        return self.n

    def same(self, other: "A") -> bool:
        return self.n == other.n

    def me(self) -> "A":
        return self


def two(a: A, b: A) -> int:
    return a.n + b.n


print(A(1), A(2), A(3))
print("print sep", A(1), A(2), sep="|", end="!\n", file=sys.stdout)
print("text", f"{A(1)} {A(2)} {A(3)}")
print("add", A(1) + A(2))
print("adds", A(1) + A(2) + A(3))
print("less", A(1) < A(2))
print("chain", A(1) < A(2) < A(3))
print("equal", A(1) == A(2))
print("max", max(A(1), A(5), A(2)))
print("min", min([A(1), A(5), A(2)]))
print("sorted", sorted([A(3), A(1), A(2)]))
print("same", A(1).same(A(2)))
print("me", A(1).me().me())
print("two", two(A(1), A(2)))
print("in", A(1) in [A(3), A(1), A(2)])
print("list", [A(1), A(2)], (A(3), A(4)), {A(5): A(6)})
print("len", len([A(1), A(2)]))
print("item", [A(1), A(2)][0])
print("str", str(A(1)), repr(A(2)))
print("if", A(1) if A(2) else A(3))
print("or", A(1) or A(2), A(3) and A(4))
print("not", not A(1))
print("sum", sum([A(1), A(2)], A(0)))
print("format", "{} {}".format(A(1), A(2)), "%s %s" % (A(3), A(4)))
print("isinstance", isinstance(A(1), A))
A(9)
A(8).n
A(7).n = 6
_ = A(1), A(2)
print("tuple")
_ = A(3), A(4)
print("again")
x, y = A(10), A(20)
print("unpacked", x, y)
xs = [A(1), A(2), A(3)]
xs += [A(4)]
xs.append(A(5))
xs.extend([A(6)])
print("remove", xs.remove(A(2)), xs)
print("index", xs.index(A(3)), xs.count(A(4)))
print("reversed", [a.n for a in reversed(xs)])
print("end")
