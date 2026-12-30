"""How containers let go."""

import sys
from collections import OrderedDict, defaultdict, deque


class A:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  -", self.name)

    def __hash__(self) -> int:
        return len(self.name)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, A) and other.name == self.name


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.next: Node | None = None

    def __del__(self) -> None:
        print("  node", self.name)


def queue(n: int) -> None:
    q = deque([A(f"q{i}") for i in range(n)])
    q.appendleft(A("ql"))
    print("queue", len(q))
    q.clear()
    print("cleared")
    q.append(A("q8"))
    q.append(A("q9"))
    print("again")


def lists(n: int) -> None:
    xs = [A(f"x{i}") for i in range(n)]
    xs[0] = A("new")
    xs[1:3] = [A("s")]
    print("sliced")
    xs.insert(0, A("i"))
    xs = xs + [A("plus")]
    print("added")
    xs.clear()
    print("cleared")


def dictionaries(n: int) -> None:
    d = {i: A(f"d{i}") for i in range(n)}
    d.update({0: A("d0 again")})
    print("updated")
    del d[1]
    print("deleted")
    o = OrderedDict([(i, A(f"o{i}")) for i in range(n)])
    o.popitem(last=False)
    print("popped")
    e: defaultdict[str, list[A]] = defaultdict(list)
    e["a"].append(A("e0"))
    e["a"].append(A("e1"))
    print("done")


def sets() -> None:
    s = {A("s")}
    s.add(A("s"))
    print("added again")
    s.discard(A("s"))
    print("discarded")
    s.add(A("last"))


def chain(n: int) -> None:
    first = Node("0")
    last = first
    for i in range(1, n):
        last.next = Node(str(i))
        last = last.next
    print("chained", last.name)


def circle() -> None:
    a, b = Node("a"), Node("b")
    a.next, b.next = b, a
    print("circle")


def nested() -> None:
    x = [(A("t0"), [A("u0"), A("u1")]), (A("t1"), [A("v0")])]
    y = {"k": (A("k0"), {"i": A("k1")})}
    print("nested", len(x), len(y))


def main() -> None:
    n = len(sys.argv) + 2
    queue(n)
    print("-")
    lists(n + 1)
    print("-")
    dictionaries(n)
    print("-")
    sets()
    print("-")
    chain(n)
    print("-")
    circle()
    print("-")
    nested()
    print("end")


main()
