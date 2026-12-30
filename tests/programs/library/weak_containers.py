"""WeakValueDictionary, WeakKeyDictionary and WeakSet: entries that go away with their objects."""

import copy
import weakref


class Part:
    def __init__(self, number: int) -> None:
        self.number = number

    def __repr__(self) -> str:
        return f"P{self.number}"


class Equal:
    """Two of these can be equal."""

    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Equal) and self.number == other.number

    def __hash__(self) -> int:
        return hash(self.number)

    def __repr__(self) -> str:
        return f"E{self.number}"


def values() -> None:
    a, b, c = Part(1), Part(2), Part(3)
    known: weakref.WeakValueDictionary[str, Part] = weakref.WeakValueDictionary({"a": a, "b": b}, c=c)
    print(len(known), list(known), list(known.items()), list(known.values()), list(known.keys()))
    print(known["a"], "a" in known, "x" in known, known.get("x"), known.get("x", a), known.get("a", b))
    try:
        print(known["x"])
    except KeyError as error:
        print("KeyError", error)
    try:
        print(known.pop("x"))
    except KeyError as error:
        print("KeyError", error)
    print(known.pop("x", None), known.pop("x", b), known.pop("a"), known.popitem())
    print(known.setdefault("b", c), known.setdefault("q", c))
    print(known == {"b": b, "q": c}, known == {"b": b}, known == known.copy(), dict(known))
    print(dict(known | {"r": a}), dict({"r": a} | known), dict(known | known))
    print([found() for found in known.valuerefs()], [found() is c for found in known.itervaluerefs()])
    del b
    print(len(known), list(known), dict(known), "b" in known)
    other = known.copy()
    known.update(e=a)
    known.update([("f", a)])
    known.update({"g": a}, h=c)
    known |= {"i": a}
    print(dict(known), dict(other), bool(known))
    del a
    print(dict(known), len(known))
    try:
        del known["nope"]
    except KeyError as error:
        print("KeyError", error)
    del known["q"]
    known["h"] = Part(9)
    print(len(known), list(known.items()))
    known.clear()
    print(len(known), bool(known), dict(other))
    try:
        print(known.popitem())
    except KeyError as error:
        print("KeyError", error)
    pairs = [("one", c), ("two", c)]
    print(dict(weakref.WeakValueDictionary(pairs)), dict(weakref.WeakValueDictionary(other)))
    numbers: weakref.WeakValueDictionary[int, Part] = weakref.WeakValueDictionary()
    for number in range(5):
        numbers[number] = Part(number)
    print(len(numbers), numbers.get(4))


def keys() -> None:
    a, b, c = Equal(1), Equal(2), Equal(3)
    known: weakref.WeakKeyDictionary[Equal, int] = weakref.WeakKeyDictionary({a: 1, b: 2})
    print(len(known), list(known), list(known.items()), list(known.values()), list(known.keys()))
    print(known[a], known[Equal(1)], a in known, c in known, known.get(c), known.get(c, 5))
    print([found() for found in known.keyrefs()], known.pop(c, 7), known.pop(a), known.setdefault(a, 9))
    print(known.popitem(), dict(known))
    known[a] = 3
    known[c] = 4
    print(dict(known), known == {a: 3, b: 2, c: 4}, known == {a: 3}, known == copy.copy(known))
    try:
        print(len(known), known[Equal(9)])
    except KeyError:
        print("KeyError")
    try:
        known.pop(Equal(9))
    except KeyError:
        print("KeyError")
    del a
    print(dict(known), len(known), Equal(1) in known)
    print(dict(known | {b: 1}), dict({b: 1} | known), dict(known.copy()))
    known.update({c: 40})
    known.update([(b, 20)])
    known |= [(b, 21)]
    print(dict(known))
    del known[b]
    print(dict(known))
    known.clear()
    try:
        print(known.popitem())
    except KeyError as error:
        print("KeyError", error)


def sets() -> None:
    b, c, d = Equal(2), Equal(3), Equal(4)
    some = weakref.WeakSet([b, c])
    print(len(some), sorted(item.number for item in some), b in some, d in some, Equal(2) in some)
    print(some == weakref.WeakSet([c, b]), some == weakref.WeakSet([c]))
    print(some <= weakref.WeakSet([b, c]), some < {b, c}, some > {b}, some >= {b, c, d}, some.issubset([b, c, d]))
    print(some.issuperset([b]), some.isdisjoint([c]), some.isdisjoint([d]))
    print(list(some - {b}), list(some & {b, d}), len(some | {d}), len(some ^ {b, d}))
    print(list(some.difference([c])), len(some.union([d])), len(some.copy()), len(some.symmetric_difference([b])))
    some.discard(b)
    some.discard(d)
    print(list(some))
    some.add(b)
    some.remove(c)
    print(list(some))
    try:
        some.remove(c)
    except KeyError:
        print("KeyError")
    some |= [c, d]
    some -= [d]
    print(len(some))
    some &= [c, d]
    some ^= [b, c]
    print(list(some))
    del b
    print(len(some), list(some))
    some.update([c, d])
    print(some.pop() in {c, d}, len(some))
    some.clear()
    try:
        print(some.pop())
    except KeyError as error:
        print("KeyError", error)
    print(weakref.WeakSet([c]) == weakref.WeakSet([d]), bool(some))


def while_going() -> None:
    parts = [Part(number) for number in range(6)]
    known = weakref.WeakSet(parts)
    seen = 0
    for part in known:
        parts = [other for other in parts if other is part]
        seen += 1
    print(seen, len(parts))
    cache: weakref.WeakValueDictionary[int, Part] = weakref.WeakValueDictionary()

    def part_of(number: int) -> Part:
        found = cache.get(number)
        if found is None:
            found = Part(number)
            cache[number] = found
        return found

    first = part_of(1)
    print(part_of(1) is first, part_of(2) is part_of(2), len(cache))
    found = part_of(2)
    print(len(cache), found)


values()
keys()
sets()
while_going()
