"""In which order the items of a slice end."""


class Loud:
    def __init__(self, name: int) -> None:
        self.name = name

    def __del__(self) -> None:
        print("-", self.name, end=" ")


def make(first: int, count: int) -> list[Loud]:
    return [Loud(first + i) for i in range(count)]


def rest(what: str, items: list[Loud]) -> None:
    print("|", what, [item.name for item in items])
    items.clear()
    print("| cleared")


xs = make(0, 5)
del xs[1:4]
rest("a slice", xs)
xs = make(0, 7)
del xs[::2]
rest("each second one", xs)
xs = make(0, 7)
del xs[5:0:-2]
rest("each second one from the end", xs)
xs = make(0, 5)
del xs[::-1]
rest("all from the end", xs)
xs = make(0, 5)
xs[1:3] = make(10, 3)
rest("a slice for another one", xs)
xs = make(0, 5)
xs[::2] = make(10, 3)
rest("each second one for others", xs)
xs = make(0, 5)
xs[::-2] = make(10, 3)
rest("each second one from the end for others", xs)
pairs = [(Loud(i), Loud(i + 10)) for i in range(4)]
del pairs[::3]
print("| pairs", len(pairs))
