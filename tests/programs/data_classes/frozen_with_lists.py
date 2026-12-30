"""Frozen data classes with a list, which has no hash, next to attributes that don't count."""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Page:
    title: str
    visits: int = field(default=0, compare=False)
    words: list[str] = field(default_factory=list)


@dataclass(frozen=True)
class Shelf:
    number: int
    pages: dict[str, Page] = field(repr=False)
    notes: set[str] = field(default_factory=set, compare=False)


@dataclass(frozen=True)
class Known:
    name: str
    aliases: list[str] = field(default_factory=list, hash=False)


first, second = Page("one", 5, ["a"]), Page("one", 7, ["a"])
print(first, first == second, first == Page("one", 5), [first].index(second), first in [second])
shelf = Shelf(1, {"one": first}, {"new"})
print(shelf, shelf == Shelf(1, {"one": second}), shelf.pages["one"].words)
print({Known("a", ["b"]): 1}[Known("a", ["b"])], len({Known("a"), Known("a", ["c"])}))
