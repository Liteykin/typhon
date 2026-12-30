"""`xs[i] += more` after the list was emptied."""


def add(xs: list[int], i: int, more: int) -> None:
    xs[i] += more


xs = [7, 8, 9]
for i in [-1, -3, 2, 0]:
    add(xs, i, 5)
    print(xs)
    if i == 2:
        xs.clear()
