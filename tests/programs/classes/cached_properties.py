"""Values that are computed once, when somebody first asks for them."""

import functools
import sys
from functools import cached_property


class Data:
    def __init__(self, items: list[int]) -> None:
        self.items = items

    @cached_property
    def total(self) -> int:
        print("adding")
        return sum(self.items)

    @functools.cached_property
    def label(self) -> str:
        if not self.items:
            raise ValueError("nothing")
        return f"{len(self.items)} items, {self.total}"

    @cached_property
    def maybe(self) -> str:
        if len(self.items) > 1:
            raise AttributeError("no maybe")
        return "yes"


d = Data([len(sys.argv), 2, 3])
print(vars(d))
print(d.label, d.total)
print(vars(d))
d.items.append(100)
print(d.total)
del d.total
print(d.total, d.label)
d.total = 5
print(d.total, d.total + 1)
d.total += 3
print(d.total)
print(hasattr(d, "maybe"), getattr(d, "maybe", "none"), hasattr(d, "total"))
try:
    print(d.maybe)
except AttributeError as problem:
    print(problem)
e = Data([])
try:
    print(e.label)
except ValueError as problem:
    print(problem)
print(e.maybe, vars(e))
try:
    del e.total
except AttributeError as problem:
    print(problem)
for name in ["total", "label", "maybe", "other"]:
    print(name, name in vars(d), hasattr(d, name), getattr(d, name, None))
print(d.__dict__)
