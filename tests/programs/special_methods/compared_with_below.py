"""Who is asked first, if the class of the right side is below the one of the left side."""


class A:
    def __init__(self, n: int) -> None:
        self.n = n

    def __lt__(self, other: A) -> bool:
        print("A lt", end=" ")
        return self.n < other.n

    def __gt__(self, other: A) -> bool:
        print("A gt", end=" ")
        return self.n > other.n

    def __eq__(self, other: object) -> bool:
        print("A eq", end=" ")
        return isinstance(other, A) and self.n == other.n


class B(A):
    def __gt__(self, other: A) -> bool:
        print("B gt", end=" ")
        return self.n > other.n

    def __eq__(self, other: object) -> bool:
        print("B eq", end=" ")
        return isinstance(other, A) and self.n == other.n


class C(A):
    pass


a, b, c = A(1), B(2), C(3)
print(a < b)
print(a > b)
print(b < a)
print(a == b)
print(a != b)
print(b == a)
print(a < c)
print(c < b)
