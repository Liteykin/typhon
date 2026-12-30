"""The order in which a dictionary or a set lets go of its objects."""


class End:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("end", self.name)


class Key(End):
    def __hash__(self) -> int:
        return hash(self.name)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Key) and self.name == other.name


def ends(*names: str) -> dict[int, End]:
    return {place: End(name) for place, name in enumerate(names)}


# All of them


all_ends = ends("a", "b", "c")
all_ends.clear()
print("cleared", len(all_ends))

by_key = {Key("k1"): End("v1"), Key("k2"): End("v2")}
by_key.clear()
print("cleared", len(by_key))

pairs = {1: (End("left"), End("right")), 2: (End("last left"), End("last right"))}
pairs.clear()
print("cleared", len(pairs))

lists = {"x": [End("x1"), End("x2")], "y": [End("y1")]}
lists.clear()
print("cleared", len(lists))

several: dict[int, End | int] = {1: End("one"), 2: 2, 3: End("three")}
several.clear()
print("cleared", len(several))


# Values that others replace


old = {0: End("0"), 3: End("3"), 2: End("2")}
old |= {3: End("new 3"), 2: End("new 2")}
print("or")
old.update({2: End("last 2"), 0: End("last 0"), 3: End("last 3")})
print("update")
old.update([(3, End("other 3")), (2, End("other 2"))])
print("pairs")
for key, value in {3: End("3 by hand"), 2: End("2 by hand")}.items():
    old[key] = value
print("by hand")
del value

both = {1: (End("1 left"), End("1 right")), 2: (End("2 left"), End("2 right"))}
both.update({2: (End("new 2 left"), End("new 2 right")), 1: (End("new 1 left"), End("new 1 right"))})
print("done")
