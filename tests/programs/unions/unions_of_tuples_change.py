"""A tuple where another one with wider types is wanted."""


def size_of(shape: tuple[str, int | float]) -> int | float:
    return shape[1]


shapes = [("circle", 1), ("square", 2.5)]
print([size_of(s) for s in shapes])


figures: list[tuple[str, int | float]] = [("circle", 1), ("square", 2.5)]
print(figures)
rows = [("circle", 1), ("square", 2.5)]
print(rows)
for row in rows:
    print(row)
    other: tuple[str, int | float] = row
    print(other, other[1])


def last(row: tuple[int, int | str] | None) -> int | str | None:
    return None if row is None else row[1]


def pick(n: int) -> tuple[int, int] | tuple[int, str] | None:
    return None if n == 0 else (n, "x" * n) if n % 2 else (n, n)


print([last(pick(n)) for n in range(4)])


def look(pair: tuple[int, int] | tuple[str, str | None]) -> None:
    print(pair)


a = ("x", "y")
look(a)
b: tuple[int, int] | tuple[str, str] = ("p", "q")
look(b)


def more(pair: tuple[int, str] | tuple[str, int | str]) -> None:
    print(pair)


c = ("x", 3)
more(c)
more(("z", "w"))
more((1, "w"))


def show(row: tuple[int, ...] | tuple[str, ...]) -> None:
    print(row)


d = ("x", "y", "z")
show(d)
show((1, 2))


def nested(value: tuple[int, tuple[int, int | str]] | str) -> None:
    print(value)


for item in [(1, (2, 3)), (4, (5, "six"))]:
    nested(item)
nested("text")


def maybe(pair: tuple[int, int | None] | tuple[int, str] | None) -> None:
    print(pair)


f = (1, 2)
maybe(f)
g = (1, "two")
maybe(g)
maybe(None)
