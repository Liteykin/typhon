"""Dictionaries and sets as attributes, with objects as their values, and in loops."""

from dataclasses import dataclass


class Node:
    def __init__(self, name: str) -> None:
        self.name = name
        self.links: dict[str, Node] = {}
        self.seen: set[str] = set()


@dataclass
class Counter:
    counts: dict[str, int]
    order: list[str]

    def add(self, name: str) -> None:
        if name not in self.counts:
            self.counts[name] = 0
            self.order.append(name)
        self.counts[name] += 1


def objects() -> None:
    a, b = Node("a"), Node("b")
    a.links["b"] = b
    b.links["a"] = a
    a.links["self"] = a
    print(a.links["b"].links["a"].name, len(a.links))
    a.seen |= {"x"}
    a.seen.update(["y", "z"], {"w"})
    print(sorted(a.seen))
    known = {a: 1, b: 2}
    print(known[a], known[b], Node("c") in known, known.get(a))
    c = Counter({}, [])
    for word in "to be or not to be".split():
        c.add(word)
    print(c)


def large() -> None:
    d: dict[int, int] = {}
    for i in range(20000):
        d[i * 7919 % 100003] = i
    total = 0
    for k, v in d.items():
        total += k * v
    for i in range(0, 20000, 3):
        del d[i * 7919 % 100003]
    for k in d:
        total += k
    print(total, len(d))
    s = {i * i % 1009 for i in range(5000)}
    print(sum(s), len(s), list(s)[:20])
    w = {str(i): [i] for i in range(3000)}
    for i in range(0, 3000, 2):
        w.pop(str(i)).append(3)
    print(len(w), sum(v[0] for v in w.values()), list(w)[:4])


def in_loops() -> None:
    words = {"a": 1, "b": 2, "c": 3}
    for k in list(words):
        if words[k] == 2:
            del words[k]
    print(words)
    for k, v in words.items():
        words[k] = v * 2
    print(words)
    out = [f"{k}={v}" for k, v in sorted(words.items(), key=lambda p: -p[1])]
    print(", ".join(out))
    for i, (k, v) in enumerate(words.items()):
        print(i, k, v)
    print(any(v > 5 for v in words.values()), all(k < "z" for k in words))
    for k in reversed(words):
        print(k)
    print(max(words, key=lambda k: words[k]), min(words.values()))
    print(3 in words.values(), "a" in words.keys(), 6 in words.values())
    print(5 in range(10), 11 in range(10), 4 in (x * 2 for x in range(5)))


def optional() -> None:
    d: dict[str, int | None] = {"a": None, "b": 3}
    print(d, d["a"], d.get("a"), d.get("q"))
    e: dict[str | None, int] = {None: 1, "x": 2}
    print(e, e[None], None in e, e.get("x"))
    f: dict[str, list[int] | None] = {"a": None}
    f["a"] = [1]
    v = f["a"]
    if v is not None:
        v.append(2)
    print(f, f.get("b"))
    t: dict[str, tuple[int, str]] = {"p": (1, "x")}
    t["p"] = (t["p"][0] + 1, t["p"][1] + "y")
    print(t)
    k: set[tuple[str, int]] = {("a", 1)}
    k.add(("a", 1))
    k.add(("b", 1))
    print(len(k), ("b", 1) in k, ("c", 1) in k)


def sets() -> None:
    a = {1, 2, 3, 4}
    b = {3, 4, 5}
    a &= b
    print(a)
    a |= {9}
    a -= {3}
    a ^= {4, 100}
    print(a)
    print(b.union([7], (8,)), b.intersection([4, 5, 6]), b.difference({3}), b.symmetric_difference([3, 77]))
    print(b.issubset(range(10)), b.issuperset([3]), b.copy() is b)
    while b:
        print(b.pop(), end=" ")
    print(b)


objects()
large()
in_loops()
optional()
sets()
