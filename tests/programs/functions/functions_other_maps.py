"""Attributes and methods called `map` and `filter` next to the functions with these names."""


class Grid:
    def __init__(self, map: list[str]) -> None:
        self.map = map

    def filter(self, c: str) -> list[str]:
        return [row for row in self.map if c in row]


def scale(xs: list[int], by: int) -> list[int]:
    return [x * by for x in xs]


g = Grid(["ab", "bc"])
print(g.map, g.filter("a"))
total = 0
for x in filter(lambda n: n % 2, [1, 2, 3, 4, 5]):
    total += x
print(total)


def pick(names: list[str], length: int) -> list[str]:
    return list(filter(lambda n: len(n) == length, names))


print(pick(["a", "bb", "cc"], 2))
sizes: list[int] = []
for n in map(len, pick(["a", "bb", "cc"], 2)):
    sizes.append(n)
    if n > 1:
        break
print(sizes)
