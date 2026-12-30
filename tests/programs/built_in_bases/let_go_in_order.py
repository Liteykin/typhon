"""What classes below built-in types let go of, and in which order."""
import sys
from collections import Counter, OrderedDict, UserDict, UserList, defaultdict, deque


class Noisy:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("bye", self.name)

    def __repr__(self) -> str:
        return self.name


class Stack(list[Noisy]):
    def __init__(self, name: str) -> None:
        super().__init__()
        self.first = Noisy(name + " first")
        self.second = Noisy(name + " second")


class Ends(list[Noisy]):
    def __del__(self) -> None:
        print("end of", len(self), self)


class Table(dict[str, Noisy]):
    def __init__(self) -> None:
        super().__init__()
        self.owner = Noisy("owner")

    def __del__(self) -> None:
        print("end of table", list(self))


class Lru(OrderedDict[str, Noisy]):
    def __del__(self) -> None:
        print("end of lru", len(self))


class Row(deque[Noisy]):
    pass


class Groups(defaultdict[str, list[Noisy]]):
    pass


class User(UserDict[str, Noisy]):
    pass


class Users(UserList[Noisy]):
    pass


def stack(n: int) -> None:
    s = Stack("s")
    for i in range(n):
        s.append(Noisy(f"item {i}"))
    print("made", len(s))


def ends(n: int) -> None:
    s = Ends()
    s.extend([Noisy(f"e{i}") for i in range(n)])
    del s[0]
    print("one gone")
    s.pop()
    print("popped")
    s.clear()
    print("cleared")
    s += [Noisy("x"), Noisy("y")]


def table(n: int) -> None:
    t = Table()
    for i in range(n):
        t[f"k{i}"] = Noisy(f"v{i}")
    t["k0"] = Noisy("new")
    print("replaced")
    del t["k1"]
    print("deleted")


def others(n: int) -> None:
    u = Lru()
    for i in range(n):
        u[f"k{i}"] = Noisy(f"l{i}")
    u.popitem(last=False)
    print("popped")
    r = Row(Noisy(f"r{i}") for i in range(n))
    r.rotate(1)
    del u
    print("next")
    del r
    print("next")
    g = Groups(list)
    g["a"].append(Noisy("ga"))
    g["b"].append(Noisy("gb"))
    del g
    print("next")
    d = User({"a": Noisy("ua"), "b": Noisy("ub")})
    del d
    print("next")
    w = Users([Noisy("wa"), Noisy("wb")])
    del w


n = len(sys.argv) + 2
stack(n)
print("--")
ends(n)
print("--")
table(n)
print("--")
others(n)
print("done")
