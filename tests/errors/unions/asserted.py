"""`None` where an attribute or method is needed, told only once until something can change it."""


class A:
    def __init__(self, n: int, next: A | None = None) -> None:
        self.n = n
        self.next = next

    def load(self) -> int:
        self.next = self
        return 1

    def names(self) -> list[int]:
        return [self.n]


def certain(a: A | None, b: A | None, c: A, d: str | None) -> int:
    if a.n > 1:
        return len(d)
    for n in b.names():
        print(n)
    c.next.next = b
    return c.n


def not_each_time(a: A | None, b: A | None, c: A, on: bool) -> int:
    if on and a.n > 1:
        return 1
    while b.n > 1:
        return 2
    if on: return c.next.n
    return 0


def in_parts(a: A | None, b: A | None, c: A, on: bool) -> list[int]:
    if on:
        return [1]
    elif a.n > 2:
        return [2]
    many = [b.n for _ in range(0)]
    n = c.load() + c.next.n
    return many + [n]


def in_lines(a: A | None, b: A | None) -> int:
    print(1); print(a.n)
    return max(
        1,
        b.n,
    )
