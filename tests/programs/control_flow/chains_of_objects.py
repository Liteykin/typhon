"""Chains of comparisons between objects, and conditions that ask them."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __lt__(self, other: "A") -> bool:
        print("lt", self.n, other.n)
        return self.n < other.n

    def __eq__(self, other: object) -> bool:
        print("eq", self.n)
        return isinstance(other, A) and self.n == other.n

    def __contains__(self, other: "A") -> bool:
        print("in", self.n, other.n)
        return self.n > other.n


def make(n: int) -> A:
    print("make", n)
    return A(n)


a, b, c = A(1), A(2), A(3)
print(a < b < c, a < c < b, c < a < b, c < b < a)
print(A(1) < A(2) < A(3), A(3) < A(2) < A(1))
print(make(1) < make(2) < make(3), make(3) < make(2) < make(1))
print(a == a == a, a == b == c, a != b != c)
print(a in b in c, a in b in a, c in b in a)
print(a < b == b, a < b in c, 1 < 2 < 3, a > b > c, c > b > a)
if a < b < c and not c < b < a:
    print("yes")
while c < b < a:
    print("never")
print("one" if a < b < c else "other", [x.n for x in (a, b, c) if a < x < c])


class B:
    def __init__(self, n: int) -> None:
        self.n = n

    def __bool__(self) -> bool:
        print("bool", self.n)
        return self.n > 1

    def __lt__(self, other: int) -> bool:
        print("lt", self.n, other)
        return self.n < other


class C:
    def __init__(self, items: list[int]) -> None:
        self.items = items

    def __len__(self) -> int:
        print("len", self.items)
        return len(self.items)


x, y, d, e = B(1), B(2), C([]), C([1])
if y or x:
    print("or")
if x and y:
    print("and")
if d and e or e:
    print("lens")
print("both" if x < 1 and x < 2 else "none", "any" if x < 2 or x < 1 else "none")
while x and y or d:
    print("never")
print(bool(y or x), not (x and y), (y or x).n, (x and y).n)
