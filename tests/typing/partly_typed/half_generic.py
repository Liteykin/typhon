"""Somebody wrote the type parameters, but not everything that they decide."""


def rev[T](xs: list[T]) -> list[T]:
    out = []
    best = None
    for x in xs:
        out.insert(0, x)
        best = x
    print(best)
    return out


class Bag[T]:
    def __init__(self) -> None:
        self.items = []

    def add(self, item: T):
        self.items.append(item)

    def last(self):
        return self.items[-1]


print(rev([1, 2]), rev(["a", "b"]))
b = Bag[int]()
b.add(2)
print(b.last() + 1)
