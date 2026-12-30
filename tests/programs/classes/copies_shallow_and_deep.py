"""`copy.copy` and `copy.deepcopy` of lists, objects, circles and what has its own `__copy__`."""

import copy
from collections.abc import Callable
from collections import Counter, OrderedDict, defaultdict, deque
from copy import deepcopy
from dataclasses import dataclass, field


@dataclass
class Node:
    name: str
    tags: list[str] = field(default_factory=list)
    next: Node | None = None


class Tree:
    def __init__(self, value: int, left: Tree | None = None, right: Tree | None = None) -> None:
        self.value = value
        self.left = left
        self.right = right
        self.up: Tree | None = None


class Big(Tree):
    def __init__(self) -> None:
        super().__init__(5)
        self.more = {"a": [1]}


@dataclass(frozen=True)
class Point:
    x: int
    names: tuple[str, ...]


grid = [[0] * 3 for _ in range(2)]
flat = copy.copy(grid)
deep = copy.deepcopy(grid)
grid[0][0] = 1
grid.append([9])
print(grid, flat, deep)

same = [1]
twice = [same, same]
new = deepcopy(twice)
new[0].append(2)
print(new, twice, new[0] is new[1], new[0] is same)

a = Node("a", ["x"])
a.next = a
b = deepcopy(a)
print(b.next is b, b.name, b.tags, b is a, b.tags is a.tags)
c = copy.copy(a)
print(c.next is a, c.tags is a.tags, c is a)

root = Tree(1, Tree(2), Big())
assert root.left is not None and root.right is not None
root.left.up = root
other = deepcopy(root)
assert other.left is not None and other.right is not None
print(other.left.up is other, other.right.value, type(other.right).__name__)
if isinstance(other.right, Big) and isinstance(root.right, Big):
    other.right.more["a"].append(2)
    print(other.right.more, root.right.more)

nested = {"a": {1: [1.5]}, "b": {}}
clone = deepcopy(nested)
clone["a"][1].append(2.5)
clone["c"] = {}
print(nested, clone)
print(
    deepcopy({3, 1, 2}), copy.copy({"k"}), deepcopy((1, [2], "a")), copy.copy((1, [2])), deepcopy("text"), deepcopy(5)
)
print(deepcopy(Point(1, ("a", "b"))), copy.copy(Point(2, ())), deepcopy([None, "a"]))
d: deque[list[int]] = deque([[1], [2]], maxlen=3)
e = deepcopy(d)
e[0].append(5)
e.append([3])
e.append([4])
print(d, e, copy.copy(d))
print(deepcopy(Counter("aab")), deepcopy(OrderedDict([("a", [1])])), copy.copy(Counter("ab")))
f: defaultdict[str, list[int]] = defaultdict(list)
f["a"].append(1)
g = copy.copy(f)
g["a"].append(2)
g["b"].append(3)
print(dict(f), dict(g))
maybe: list[int] | None = [1]
if len(grid) > 100:
    maybe = None
copied = deepcopy(maybe)
print(copied, copied is maybe, copy.copy(maybe) is maybe)
mixed: list[int | str | list[int]] = [1, "a", [2]]
mixed2 = deepcopy(mixed)
print(mixed2, copy.replace(Point(1, ()), x=5))
chain = Node("0")
for i in range(1, 100):
    chain = Node(str(i), [], chain)
long = deepcopy(chain)
count = 0
walk: Node | None = long
while walk is not None:
    count += len(walk.name)
    walk = walk.next
print(count)
rows = [(i, [i]) for i in range(5)]
rows2 = deepcopy(rows)
rows2[0][1].append(1)
print(rows, rows2)
sets = {i * 7 for i in range(20)}
for i in range(15):
    sets.discard(i * 7)
print(deepcopy([sets]), [sets])
h = deepcopy(f)
h["a"].append(7)
h["z"].append(8)
print(dict(f), dict(h))


class Button:
    def __init__(self, on: Callable[[int], int]) -> None:
        self.on = on
        self.seen = [0]


def make() -> Button:
    extra = 5
    return Button(lambda x: x + extra)


one = make()
two = deepcopy(one)
two.seen.append(two.on(1))
print(one.seen, two.seen, copy.copy(one).seen is one.seen)
