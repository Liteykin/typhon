"""Which of two values is asked first with `==`, if their types allow objects, numbers, texts and `None`."""


class Limit:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        print("  limit", self.n, end="")
        return isinstance(other, Limit) and self.n <= other.n


class Number(Limit):
    def __eq__(self, other: object) -> bool:
        print("  number", self.n, end="")
        if not isinstance(other, int):
            return NotImplemented
        return self.n == other


class Scaled(Limit):
    def __eq__(self, other: object, scale: int = 2, *, more: int = 1) -> bool:
        print("  scaled", self.n * scale + more, end="")
        return not isinstance(other, Limit) or self.n * scale + more <= other.n


type Some = Limit | int | str | None


def limit(n: int) -> Limit:
    return Number(n) if n == 3 else Scaled(n) if n == 4 else Limit(n)


def maybe(n: int) -> Limit | None:
    return limit(n) if n > 0 else None


def union(n: int) -> Limit | int:
    return limit(n) if n > 0 else n


def some(n: int) -> Some:
    return limit(n) if n > 0 else [None, "x", -2][n]


for a in range(-2, 5):
    for b in range(-2, 5):
        print(a, b)
        if a > 0:
            print("", limit(a) == maybe(b), limit(a) == union(b), limit(a) == some(b), limit(a) != some(b))
        if b > 0:
            print("", maybe(a) == limit(b), union(a) == limit(b), some(a) == limit(b), some(a) != limit(b))
        print("", maybe(a) == union(b), maybe(a) == some(b), union(a) == maybe(b), some(a) == maybe(b))
        print("", union(a) == union(b), union(a) == some(b), some(a) == union(b), some(a) == some(b))
        if 3 not in (a, b):
            print("", some(a) in [some(b)], some(a) in (some(b), limit(1)), [some(a)] == [some(b)])
