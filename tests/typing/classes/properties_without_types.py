"""All kinds of properties without types."""

import sys
from functools import cached_property


class Data:
    def __init__(self, items):
        self.items = items

    @cached_property
    def total(self):
        return sum(self.items)

    @cached_property
    def label(self):
        return f"{len(self.items)} items"

    @property
    def size(self):
        return len(self.items)

    @size.setter
    def size(self, value):
        self.items = self.items[:value]

    @size.deleter
    def size(self):
        self.items = []

    def _get(self):
        return self.items[0]

    def _set(self, value):
        self.items[0] = value

    first = property(_get, _set)


d = Data([len(sys.argv), 2, 3])
print(d.total, d.label, d.size, d.first)
d.first = 10
d.size = 2
print(d.items, d.total)
del d.total
print(d.total)
del d.size
print(d.items)
