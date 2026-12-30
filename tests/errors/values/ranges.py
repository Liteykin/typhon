"""What a `range` and a `slice` can't do."""


class Shelf:
    def __init__(self, books: list[str]) -> None:
        self.books = books

    def __getitem__(self, key: int) -> str:
        return self.books[key]


def pick(xs: list[int], key: int | slice) -> None:
    print(xs[key])


r = range(5)
s = slice(1, 3)
print("a" in r)
print(r < range(6))
print(r == [0, 1, 2, 3, 4])
r[0] = 1
r.start = 2
s.stop = 4
print(s == 3, slice(*[len("ab")]))
print(slice("a", "b"))
print(r.stopp)
print(Shelf(["a", "b"])[0:1])
print(range(1.5))
