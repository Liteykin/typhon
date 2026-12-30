"""Classes, `None`, and objects that own each other."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Point:
    x: float
    y: float = 0.0

    def moved(self, x: float, y: float) -> Point:
        return Point(self.x + x, self.y + y)


@dataclass
class Shape:
    corners: list[Point]
    closed: bool = True
    count: int = 0
    inner: Shape | None = None


class Tree:
    """A binary tree that isn't balanced."""

    def __init__(self, key: int) -> None:
        self.key = key
        self.left: Tree | None = None
        self.right: Tree | None = None

    def insert(self, key: int) -> None:
        if key < self.key:
            if self.left is None:
                self.left = Tree(key)
            else:
                self.left.insert(key)
        elif self.right is None:
            self.right = Tree(key)
        else:
            self.right.insert(key)

    def keys(self, out: list[int]) -> None:
        if self.left is not None:
            self.left.keys(out)
        out.append(self.key)
        if self.right:
            self.right.keys(out)


class Node:
    def __init__(self, value: int, next: Node | None = None) -> None:
        self.value = value
        self.next = next
        self.others: list[Node] = []


class Account:
    limit: int = 100
    history: list[int]

    def __init__(self, balance: int) -> None:
        self.balance = balance
        self.history = []

    def add(self, amount: int) -> bool:
        if self.balance + amount > self.limit:
            return False
        self.balance += amount
        self.history.append(amount)
        return True


def total(node: Node | None) -> int:
    result = 0
    while node is not None:
        result += node.value
        node = node.next
    return result


def reverse(node: Node | None) -> Node | None:
    done: Node | None = None
    while node is not None:
        rest = node.next
        node.next = done
        done = node
        node = rest
    return done


def find(node: Node | None, value: int) -> Node | None:
    while node is not None and node.value != value:
        node = node.next
    return node


def ring(size: int) -> Node:
    """Nothing but the collector can find these after the last use."""
    first = Node(0)
    last = first
    for value in range(1, size):
        last.next = Node(value)
        last = last.next
        last.others.append(first)
    last.next = first
    return first


p = Point(1.5)
q = p.moved(1.0, 2.0)
print(p, q, p == Point(1.5, 0.0), p == q, p is p, p != q)
p.x = p.y = 3.0
p.x -= 0.5
print(p)

shape = Shape([p, q, p])
shape.corners[0].x = -1.0
shape.inner = Shape([], False, inner=Shape([Point(0.0)]))
print(shape)
shape.inner.inner = shape
print(shape)
print(shape.inner == Shape([], False), Shape([]) == Shape([]), shape.corners[2] is p)

tree = Tree(50)
number = 7
for _ in range(40):
    number = number * 73 % 101
    tree.insert(number)
found: list[int] = []
tree.keys(found)
print(found, found == sorted(found))

nodes = Node(1, Node(2, Node(3)))
print(total(nodes), total(None))
back = reverse(nodes)
print(total(back), back.value if back is not None else 0, nodes.next is None)
two = find(back, 2)
print(two is not None and two.value == 2, find(back, 9) is None, two.value if two else 0)
if two is not None:
    two.next = two
    two.others = [two, two]
    print(len(two.others[1].others))

count = 0
for size in range(1, 300):
    count += ring(size % 7 + 1).value + len(ring(3).others)
print(count)

account = Account(20)
print([account.add(n) for n in [50, 40, 30, -5]], account.balance, account.history)
other = account
other.limit = 1000
print(account.add(500), account.balance, other.limit, Account(1).limit)

# A long chain must not use up the stack when it goes away.
chain: Node | None = None
for i in range(200_000):
    chain = Node(i, chain)
print(total(chain))
chain = None

# What a loop goes over can go away meanwhile.
kept = [Node(1), Node(2), Node(3)]
for node in kept:
    kept = [Node(node.value * 10)]
    print(node.value, kept[0].value)
points = [Point(float(i), -float(i)) for i in range(3)]
last = points.pop()
points.clear()
print(last, points)
spare: list[Point | None] = [None] * 3
spare[1] = last
print(spare, spare[1] is last, spare[0] is None)
for maybe in spare:
    if maybe is None:
        print("nothing")
        continue
    print(maybe.x)
