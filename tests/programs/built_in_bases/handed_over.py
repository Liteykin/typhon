"""Handing objects over where only their base is wanted, and going through dictionaries."""
import copy
import json
import sys
from collections import Counter, OrderedDict, defaultdict
from dataclasses import dataclass, field


class Stack[T](list[T]):
    def push(self, item: T) -> None:
        self.append(item)

    def peek(self) -> T:
        return self[-1]


class Table(dict[str, int]):
    def total(self) -> int:
        return sum(self.values())


class Graph[K](dict[K, set[K]]):
    def connect(self, a: K, b: K) -> None:
        self.setdefault(a, set()).add(b)
        self.setdefault(b, set()).add(a)


class Name(str):
    def shout(self) -> str:
        return self.upper() + "!"


class Port(int):
    pass


class Matrix(list[list[int]]):
    @classmethod
    def identity(cls, n: int) -> Matrix:
        return cls([[int(i == j) for j in range(n)] for i in range(n)])

    @property
    def rows(self) -> int:
        return len(self)

    def times(self, k: int) -> Matrix:
        return Matrix([[x * k for x in row] for row in self])


@dataclass
class Holder:
    name: Name
    stack: Stack[int] = field(default_factory=Stack)


def total(xs: list[int]) -> int:
    xs.append(0)
    return sum(xs)


def show(d: dict[str, int]) -> str:
    return ", ".join(f"{k}={v}" for k, v in d.items())


def greet(name: str) -> str:
    return "hi " + name


def twice(n: int) -> int:
    return n * 2


def kw(**others: int) -> int:
    return len(others)


def star(*items: int) -> int:
    return len(items)


n = len(sys.argv)
s = Stack[int]()
s.push(n)
s.push(5)
print(total(s), s, s.peek(), star(*s))
t = Table(a=1, b=n)
t2 = Table({"x": 1}, y=2)
t3 = Table([("p", 1), ("q", 2)], r=3)
t4 = Table(t)
print(show(t), t.total(), kw(**t), t2, t3, t4, t4 == t, {**t, "c": 3}, dict(t), OrderedDict(t), t | t2)
t.update(z=5)
t.update({"y": 6})
t.update([("w", 7)])
print(t, sorted(t), sorted(t.items(), key=lambda pair: -pair[1]), max(t, key=lambda k: t[k]), t.keys() & t2.keys())
g = Graph[str]()
g.connect("a", "b")
g.connect("a", "c")
print({k: sorted(v) for k, v in g.items()}, len(g), "b" in g["a"])
name = Name("ann")
print(greet(name), twice(Port(8080)), name.shout(), isinstance(name, str), isinstance(name, Name), "%s %r %d" % (name, name, Port(3)), "{} {:>6}".format(name, name))
m = Matrix.identity(3)
print(m, m.rows, m.times(3), m[1][1], [row for row in m], m.times(2) == [[2, 0, 0], [0, 2, 0], [0, 0, 2]])
h = Holder(name)
h.stack.push(3)
print(h, h == Holder(Name("ann"), Stack([3])), Holder(Name("bob")))
c = copy.copy(s)
c.push(99)
d = copy.deepcopy(m)
d[0][0] = 7
print(s, c, type(c).__name__, m, d, type(d).__name__, s.copy(), type(s.copy()).__name__)
print(json.dumps(t), json.dumps(s), json.dumps({"n": name, "p": Port(1)}))
words = Counter(Name(w) for w in "a b a".split())
print(words[Name("a")] if n > 5 else words.most_common(1), defaultdict(list, {"a": [1]}))
print(vars(h), s.__dict__ if n > 5 else "", hasattr(s, "push"), hasattr(s, "append"), hasattr(s, "nope"))
