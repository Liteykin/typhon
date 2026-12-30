"""The code of a `key` finds the list empty while it is sorted, and can't give it other items."""


def grow(xs: list[int], a: int) -> int:
    xs.append(a)
    return -a


def empty(xs: list[int], a: int) -> int:
    xs.clear()
    return -a


def both(xs: list[int], a: int) -> int:
    xs.append(a)
    xs.clear()
    return -a


def nothing(xs: list[int], a: int) -> int:
    xs.extend([])
    xs[:] = []
    xs.reverse()
    xs.sort(key=lambda b: xs[b])
    return -a


def fails(xs: list[int], a: int) -> int:
    if a == 5:
        xs.append(7)
        return xs[a]
    return len(xs)


def counts(xs: list[int], a: int) -> int:
    return -a if a not in xs and len(xs) == 0 and str(xs) == "[]" else a


def pops(xs: list[int], a: int) -> int:
    return xs.pop()


for f in [grow, empty, both, nothing, fails, counts, pops]:
    xs = [3, 1, 2, 5, 4]
    ys = xs
    try:
        xs.sort(key=lambda a: f(xs, a))
    except (ValueError, IndexError) as e:
        print(repr(e))
    print(xs, len(xs), ys is xs, ys)

xs = [3, 1, 2]
xs.sort(key=lambda a: xs.count(a) * 10 - a)
print(xs)
xs.sort(key=xs.count)
print(xs)
zs = [[2, 1], [1, 5], [0]]
zs.sort(key=lambda z: (len(zs), z[0]), reverse=True)
print(zs)
names = ["b", "a", "c"]
copies = [names, ["x"]]
names.sort(key=lambda n: (str(copies), n))
print(names, copies)
print(sorted(names, key=lambda n: -names.index(n)))


class Node:
    def __init__(self, name: str, order: list["Node"]) -> None:
        self.name = name
        self.order = order

    def __lt__(self, other: "Node") -> bool:
        return (self.name < other.name) == (len(self.order) == 0)


order: list[Node] = []
for name in "cabd":
    order.append(Node(name, order))
order.sort()
print([n.name for n in order], len(order))
order.sort(key=lambda n: n.order.count(n))
print([n.name for n in order])
order.sort(key=lambda n: n)
print([n.name for n in order])
texts = ["bb", "a"]


def inner() -> None:
    texts.sort(key=lambda t: len(t) + int(t))


try:
    try:
        inner()
    finally:
        print(texts)
except ValueError as error:
    print(error)
