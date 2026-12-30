"""`xs += items` for everything that can be gone over."""


class Box:
    def __init__(self) -> None:
        self.xs: list[int] = [0]


def twice(n: int) -> list[int]:
    out: list[int] = []
    for i in range(n):
        out += (i, i)
    out += range(2)
    out += (x * x for x in range(3))
    return out


xs = [1]
xs += (2, 3)
xs += range(4, 6)
xs += {7: 1}
xs += {8}
xs += [y * 2 for y in xs[:1]]
xs += (y for y in (10, 11) if y > 10)
xs += reversed([12, 13])
xs += map(abs, [-14])
xs += ()
print(xs, twice(2))
b = Box()
b.xs += (1, 2)
b.xs += range(2)
names = ["a"]
names += "bc"
names += "d e".split()
rows = [[1], [2]]
rows[0] += (5, 6)
rows[1] += rows[0]
d = {"a": [1]}
d["a"] += (3,)
d["a"] += d["a"]
print(b.xs, names, rows, d)
ys = xs
ys += ys
print(len(xs))
