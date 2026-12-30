"""`place op= value`, where the value shortens the same list under another name."""


def one(xs: list[int], ys: list[int]) -> None:
    xs[len(xs) - 1] += ys.pop()


def two(xs: list[list[int]], ys: list[list[int]]) -> None:
    xs[len(xs) - 1] += ys.pop()


zs: list[int] = [1, 2, 3]


def three() -> None:
    zs[len(zs) - 1] += zs.pop()


def four(d: dict[str, int], e: dict[str, int]) -> None:
    d["a"] += e.pop("a")


xs = [1, 2, 3]
try:
    one(xs, xs)
except IndexError as e:
    print(e, xs)
xss = [[1], [2]]
try:
    two(xss, xss)
except IndexError as e:
    print(e, xss)
try:
    three()
except IndexError as e:
    print(e, zs)
d = {"a": 1}
four(d, d)
print(d)


def five(d: dict[str, list[int]], e: dict[str, list[int]]) -> None:
    d["a"] += e.pop("a")


def six(rows: list[list[int]], n: int) -> None:
    for i in range(n):
        rows[i] += rows[n - 1 - i]
        rows[i] += [i]


f = {"a": [1], "b": [2]}
five(f, f)
print(f)
rows = [[1], [2], [3]]
six(rows, 3)
print(rows)
