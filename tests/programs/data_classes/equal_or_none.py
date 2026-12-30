"""`==` between data classes, where one side or a field of it can be `None`."""

from __future__ import annotations

from dataclasses import dataclass


@dataclass
class Item:
    name: list[int]
    weight: float


@dataclass
class Holder:
    best: Item | None
    count: int


@dataclass
class Twice:
    first: Holder
    second: Item | None
    text: str


def pick(items: list[Item], limit: float) -> Item | None:
    best: Item | None = None
    for item in items:
        if item.weight < limit:
            best = item
    return best


items = [Item([i], i / 2) for i in range(4)]
holder = Holder(None, 0)
print(holder.best == items[1], items[1] == holder.best, holder.best != items[1])
for limit in [0.0, 0.4, 1.2, 9.0]:
    holder.best = pick(items, limit)
    other = Holder(pick(items, limit), 0)
    print([holder.best == item for item in items], [item != holder.best for item in items])
    print(holder == other, holder != other, holder == Holder(None, 0), holder.best == other.best)
    print(holder.best in items, holder.best == pick(items, 0.4))
    both = Twice(holder, holder.best, "a")
    print(both == Twice(other, other.best, "a"), both == Twice(other, None, "a"), both == Twice(other, other.best, "b"))
pair = (holder.best, [1, 2])
print(pair == (items[3], [1, 2]), pair == (None, [1, 2]), pair != (items[3], [1]))
