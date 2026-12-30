"""Nothing catches the error, so a single test decides whether there is such an item. An empty list
has no item 0, although 0 is as far from the end as it is long.
"""


def item(xs: list[int], i: int) -> int:
    return xs[i]


xs = [7, 8, 9]
for i in [-1, -3, 2, 0]:
    print(item(xs, i))
    if i == 2:
        xs.clear()
