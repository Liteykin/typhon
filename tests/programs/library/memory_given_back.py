# Only on Unix: Windows has no `resource`.
"""Whoever owns an object last gives its memory back, however it is made and whatever it owns. If a loop forgets that,
the program needs more and more."""

import resource
import sys
from collections.abc import Callable
from dataclasses import dataclass

ROUNDS = 500_000 * len(sys.argv)


@dataclass
class Leaf:
    number: int
    uses: int = 0


@dataclass
class Named:
    name: str
    leaf: Leaf
    uses: int = 0


@dataclass
class Holder:
    leaf: Leaf | None = None
    named: Named | None = None


@dataclass
class Ring:
    number: int
    next: "Ring | None" = None


def leaves() -> int:
    holder, total = Holder(), 0
    for i in range(ROUNDS):
        holder.leaf = Leaf(i)
        holder.leaf.uses += 1
        total += holder.leaf.uses
    return total


def owners_of_others() -> int:
    holder, total = Holder(), 0
    for i in range(ROUNDS):
        holder.named = Named(str(i), Leaf(i))
        holder.named.uses += 1
        total += holder.named.uses + len(holder.named.name)
    return total


def shared() -> int:
    total = 0
    for i in range(ROUNDS):
        leaf = Leaf(i)
        both = [Named("a", leaf), Named("b", leaf)]
        both[i % 2].leaf.uses += 1
        total += both[0].leaf.uses
    return total


def rings() -> int:
    total = 0
    for i in range(ROUNDS):
        first = Ring(i)
        first.next = Ring(i + 1, first)
        total += first.next.number - i
    return total


def open_rings() -> int:
    """Each loses some of its owners before the last one, so it could have been a part of a circle."""
    total = 0
    for i in range(ROUNDS):
        first = Ring(i)
        both = [first, first, Ring(i + 1, first)]
        both[1].number += 1
        both.clear()
        total += first.number - i + len(both)
    return total


def chains() -> int:
    """Each ring but the first ends while the next one is read from it. Turning them around changes who has which."""
    total, size = 0, 100
    for i in range(ROUNDS // size):
        ring: Ring | None = None
        for number in range(size):
            ring = Ring(i + number, ring)
        turned: Ring | None = None
        while ring is not None:
            rest = ring.next
            ring.next = turned
            turned, ring = ring, rest
        first = turned
        while turned is not None:
            total += turned.number - i
            turned = turned.next
            if turned is not None and turned.number % 2:
                first = turned
        total += first.number - i if first is not None else 0
    return total


def texts() -> int:
    total, last = 0, ""
    for i in range(ROUNDS):
        last = str(i) + "é" * (i % 3)
        total += len(last)
    return total + len(last)


def growth(work: Callable[[], int]) -> int:
    """How many megabytes more than before the program needed at some time."""
    before = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    print(work())
    after = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    return (after - before) // (1_000_000 if sys.platform == "darwin" else 1000)


for work in leaves, owners_of_others, shared, rings, open_rings, chains, texts:
    print(growth(work) < 8)
