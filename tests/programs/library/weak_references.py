"""weakref.ref: who still has an object, and what happens once nobody does."""

import gc
import weakref
from dataclasses import dataclass
from typing import Callable


class Node:
    def __init__(self, name: str, parent: "Node | None" = None) -> None:
        self.name = name
        self.parent = None if parent is None else weakref.ref(parent)
        self.children: list[Node] = []
        if parent is not None:
            parent.children.append(self)

    def __repr__(self) -> str:
        return f"Node({self.name})"

    def path(self) -> str:
        above = self.parent() if self.parent is not None else None
        return self.name if above is None else f"{above.path()}/{self.name}"


class Leaf(Node):
    pass


@dataclass(frozen=True)
class Point:
    x: int
    y: int


def say(text: str) -> Callable[[weakref.ref[Node]], None]:
    return lambda gone: print(text, gone())


root = Node("root")
inner = Node("inner", root)
leaf = Leaf("leaf", inner)
print(leaf.path(), root.children)
del root
print(leaf.path(), inner.parent is not None and inner.parent())

one = Node("one")
first = weakref.ref(one)
print(first is weakref.ref(one), first(), first() is one, first == weakref.ref(one), first != weakref.ref(one))
second = weakref.ref(one, say("second"))
third = weakref.ref(one, say("third"))
fourth = weakref.ref(one, say("fourth"))
print(first is second, first == second, weakref.getweakrefcount(one))
order = [first, second, third, fourth]
print([[found is known for known in order] for found in weakref.getweakrefs(one)])
del order, third
print(weakref.getweakrefcount(one))
other = one
del one
print(first())
del other
print(first(), second(), first == first, first == second)

place = Point(1, 2)
seen = weakref.ref(place)
print(hash(seen) == hash(place), seen == weakref.ref(Point(1, 2)), seen == weakref.ref(Point(1, 3)))
again = Point(1, 2)
print(seen == weakref.ref(again), {seen: "a"}[weakref.ref(again)])
del place
print(hash(seen) == hash(again), seen == weakref.ref(again))
try:
    print(hash(weakref.ref(Node("gone"))))
except TypeError as error:
    print(error)


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name
        self.next: Loud | None = None

    def __del__(self) -> None:
        print("del", self.name, watch() is None)


def gone(name: str) -> Callable[[weakref.ref[Loud]], None]:
    return lambda found: print("callback", name, found() is None, watch() is None)


loud = Loud("loud")
watch = weakref.ref(loud)
also = weakref.ref(loud, gone("loud"))
del loud

a, b = Loud("a"), Loud("b")
a.next, b.next = b, a
watch = weakref.ref(a)
to_a, to_b = weakref.ref(a, gone("a")), weakref.ref(b, gone("b"))
del a, b
print("still there", watch() is not None)
gc.collect()
print(watch() is None, to_a() is None, to_b() is None)


class Holder:
    def __init__(self) -> None:
        self.held = Node("held")
        self.known = weakref.ref(self.held, say("inside"))


holder = Holder()
outside = weakref.ref(holder, lambda found: print("outside", found() is None))
del holder


def in_function() -> weakref.ref[Node]:
    here = Node("here")
    found = weakref.ref(here, say("in a function"))
    print("before", found())
    return found


print("after", in_function()())
items = [Node(str(number)) for number in range(4)]
known = [weakref.ref(item) for item in items]
items.pop(1)
items[0] = Node("new")
print([found() for found in known])
items.clear()
print([found() for found in known])

last = Node("last")
at_end = weakref.ref(last, say("at the end"))
early = weakref.ref(last, say("not this one"))
early = weakref.ref(last)
print("done")
