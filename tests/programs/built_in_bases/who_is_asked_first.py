"""Who gets asked, if objects of classes below built-in types meet."""
import sys


class A(list[int]):
    pass


class B(A):
    def __lt__(self, other: list[int]) -> bool:
        print("B lt", end=" ")
        return False

    def __eq__(self, other: object) -> bool:
        print("B eq", end=" ")
        return True


class C(list[int]):
    def __gt__(self, other: list[int]) -> bool:
        print("C gt", end=" ")
        return False

    def __add__(self, other: list[int]) -> list[int]:
        print("C add", end=" ")
        return [len(self) + len(other)]


class M(float):
    def __add__(self, other: float) -> M:
        return M(float(self) + float(other))

    def __radd__(self, other: float) -> M:
        return M(float(other) + float(self) + 100)

    def __mul__(self, other: M | float) -> M:
        return M(float(self) * float(other))


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __radd__(self, other: int) -> Money:
        return Money(other + self.cents)

    def __mul__(self, other: int) -> Money:
        return Money(self.cents * other)

    def __repr__(self) -> str:
        return f"Money({self.cents})"


class Count(int):
    pass


n = len(sys.argv)
a, b, c, plain = A([n]), B([n, 2]), C([3]), [n]
print(a < b, b < a, a > b, b > a, a == b, b == a, a != b, b != a, a <= b)
print(plain < b, b < plain, plain > b, plain == b, b == plain, plain != b, b != b, b == b)
print(a < c, a > c, c > a, c < a, c == a, a == c, b == c, c == b, b < c, c > b, b > c)
print(a + c, c + a, c + plain, plain + c, a + a, a + b)
x, y = M(1.5), M(n + 1)
print(x + y, x + 1.0, 1.0 + x, x * y, x * 2.0, x - y, 2.0 * x, type(x + y).__name__, type(x - y).__name__, x / y, -x, x ** 2, x // y, x % y)
k = Count(5)
print(k + Money(2), Money(3) * k, k + k, k * 2.0, k * x)
print([k] == [5], k in [5], 5 in [k], x in (1.5, 2.5))


class Version(str):
    def __lt__(self, other: Version) -> bool:
        return self.parts() < other.parts()

    def parts(self) -> list[int]:
        return [int(part) for part in self.split(".")]


versions = [Version("1.10"), Version("1.9"), Version("0.2")]
print(sorted(versions), min(versions), versions[0] < versions[1], versions[0] > versions[1], max(versions))
versions.sort()
print(versions, sorted(versions, reverse=True), sorted([str(v) for v in versions]))
