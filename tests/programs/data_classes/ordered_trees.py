"""The order of data classes that contain others of their own class."""
from __future__ import annotations

from dataclasses import dataclass, field


@dataclass(frozen=True, order=True)
class Link:
    number: int
    next: tuple[Link, ...] = ()


@dataclass(order=True)
class Folder:
    name: str
    inner: list[Folder] = field(default_factory=list)


a, b = Link(1, (Link(2),)), Link(1, (Link(3), Link(0)))
print(a < b, a > b, a <= a, max(a, b), sorted([b, a, Link(0)])[0], sorted([(b, 1), (a, 2)])[0][1])
tree = Folder("a", [Folder("b"), Folder("c", [Folder("d")])])
print(tree < Folder("a", [Folder("b"), Folder("c")]), tree < Folder("a", [Folder("c")]), min(tree.inner).name)
tree.inner.sort(reverse=True)
print([folder.name for folder in tree.inner])
