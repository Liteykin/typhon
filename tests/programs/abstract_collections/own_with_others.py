"""Own sets, mappings and sequences next to each other, and next to those of Python."""

from collections.abc import Callable, Iterable, Iterator, Mapping, MutableMapping, MutableSet, Sequence, Set


class Fixed(Set[str]):
    """Its order is the order of what it is made of."""

    def __init__(self, items: Iterable[str] = ()) -> None:
        self.items = list(dict.fromkeys(items))

    def __contains__(self, item: object) -> bool:
        return item in self.items

    def __iter__(self) -> Iterator[str]:
        return iter(self.items)

    def __len__(self) -> int:
        return len(self.items)

    def __repr__(self) -> str:
        return f"{type(self).__name__}({''.join(self.items)})"


class Open(Fixed, MutableSet[str]):
    """One that can change."""

    def add(self, item: str) -> None:
        if item not in self.items:
            self.items.append(item)

    def discard(self, item: str) -> None:
        if item in self.items:
            self.items.remove(item)


class Table(MutableMapping[str, int]):
    """A dictionary that says what happens."""

    def __init__(self, items: dict[str, int]) -> None:
        self.inside = dict(items)

    def __getitem__(self, key: str) -> int:
        return self.inside[key]

    def __setitem__(self, key: str, value: int) -> None:
        self.inside[key] = value

    def __delitem__(self, key: str) -> None:
        del self.inside[key]

    def __iter__(self) -> Iterator[str]:
        return iter(self.inside)

    def __len__(self) -> int:
        return len(self.inside)

    def __repr__(self) -> str:
        return f"Table({self.inside})"


class Line(Sequence[int]):
    """Counts up."""

    def __init__(self, count: int) -> None:
        self.count_of = count

    def __getitem__(self, index: int) -> int:
        if not -self.count_of <= index < self.count_of:
            raise IndexError("too far")
        return index % self.count_of // 2

    def __len__(self) -> int:
        return self.count_of


def attempt(what: Callable[[], object]) -> None:
    try:
        print("ok", what())
    except (KeyError, ValueError, IndexError) as error:
        print(type(error).__name__, error)


print("== sets")
a, b, small = Fixed("abc"), Fixed("cd"), Fixed("a")
print(a & b, a | b, a - b, a ^ b, a <= b, a < b, small < a, small <= a, a > small, a >= small, a > a, a >= b, a > b, a <= a, a < a)
print(a == Fixed("cba"), a == b, a == Fixed("abd"), a != b, a.isdisjoint(b), a.isdisjoint(["x"]), a.isdisjoint({"a"}), a.isdisjoint(Fixed("z")))
plain, one = {"a", "b", "c"}, {"b"}
print(a & one, a | one, a - one, a ^ one, one & a, one | a, one - a, one ^ a, sorted(plain - small), sorted(plain ^ small))
print(a == plain, a != plain, a <= plain, a < plain, a >= plain, a > plain, a == one, a > one, a >= one, a < one, a <= {"a"}, a < {"a", "b", "c", "d"})
print(a & ["b", "z"], a | ["z"], a - ["b", "z"], a ^ ["b", "z"], ["b"] & a, ["b"] | a, ["b", "z"] - a, ["b", "z"] ^ a)

print("== sets that change")
c = Open("abc")
c |= {"d"}
c |= ["e", "e"]
c |= Fixed("fa")
print(c)
c -= {"a"}
c -= ["b", "x"]
c -= Fixed("c")
print(c)
c ^= {"d"}
c ^= ["e", "g"]
c ^= Fixed("fh")
print(c)
c |= Open("abc")
c &= {"a", "b", "g"}
print(len(c), sorted(c))
c &= ["a", "g"]
print(sorted(c))
c &= Fixed("ga")
print(sorted(c), c == {"a", "g"}, c.pop() in "ag", len(c))
c.clear()
attempt(c.pop)
attempt(lambda: c.remove("q"))

print("== mappings")
table = Table({"a": 1, "b": 2, "c": 3})
print(table.pop("a"), table.pop("a", 7), table.pop("b", 7), table.pop("zz", None), table.pop("c", None), table)
attempt(lambda: table.pop("a"))
table.update({"x": 1})
table.update(Table({"y": 2}))
table.update([("z", 3)])
table.update(w=4, v=5)
print(table, table.setdefault("x", 9), table.setdefault("n", 9), table.get("q"), table.get("q", 0), "x" in table, "q" in table)
keys, values, items = table.keys(), table.values(), table.items()
print(keys, values, items, len(keys), len(values), len(items), 9 in values, 8 in values, ("x", 1) in items, ("x", 2) in items, ("q", 1) in items)
print(keys == {"x", "y"}, keys == Table({"x": 1}).keys(), keys <= {"x"}, keys >= {"x"}, keys < {"x"}, keys > {"x"}, keys.isdisjoint({"x"}))
other = Table({"x": 1, "q": 2}).keys()
print(keys <= other, keys < other, keys >= other, keys > other, sorted(keys & other), sorted(keys | other), sorted(keys - other), sorted(keys ^ other))
print(sorted(keys & {"x"}), sorted(keys | {"0"}), sorted(keys - {"x"}), sorted(keys ^ {"x", "0"}), sorted({"x", "0"} & keys))
print(sorted({"0"} | keys), {"x", "0"} - keys, sorted({"x", "0"} ^ keys), items == Table(dict(table)).items(), table == Table(dict(table)))
print(table == dict(table), table != {"x": 1}, list(table.values()), sorted(table.items() & {("x", 1), ("y", 1)}))
print(table.popitem(), len(table), table.clear(), table, bool(table))
attempt(table.popitem)

print("== sequences")
line = Line(5)
print(list(line), list(reversed(line)), 2 in line, 9 in line, line.index(1), line.index(1, 3), line.index(1, -2), line.count(1), line.count(9))
attempt(lambda: line.index(0, 2))
attempt(lambda: line.index(2, 0, -1))
attempt(lambda: line.index(9))
attempt(lambda: line.index(1, 0, 2))
attempt(lambda: line[7])


def total(numbers: Mapping[str, int] | Sequence[int]) -> int:
    return sum(numbers.values()) if isinstance(numbers, Mapping) else sum(numbers)


print(total(Table({"a": 3})), total(Line(4)), total({"b": 5}), total([1, 2]))
