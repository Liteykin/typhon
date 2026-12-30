"""Objects that end inside of everything else."""

import copy
import sys
from collections import deque
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from dataclasses import dataclass, field
from typing import NamedTuple, Protocol


class Counted:
    alive = 0

    def __init__(self, name: str) -> None:
        self.name = name
        Counted.alive += 1

    def __del__(self) -> None:
        Counted.alive -= 1
        print("  -", self.name, Counted.alive)


class Below(Counted):
    def __init__(self, name: str, part: Counted) -> None:
        super().__init__(name)
        self.part = part

    def __del__(self) -> None:
        print("  below", self.name)
        super().__del__()


@dataclass
class Record:
    n: int
    parts: list[Counted] = field(default_factory=list)

    def __del__(self) -> None:
        print("  record", self.n, len(self.parts))


class Pair(NamedTuple):
    left: Counted
    right: Counted


class Named(Protocol):
    name: str


class Failure(Exception):
    def __init__(self, what: Counted) -> None:
        super().__init__("failure")
        self.what = what


def show(thing: Named) -> str:
    return thing.name


def attributes() -> None:
    b = Below("b", Counted("part1"))
    b.part = Counted("part2")
    print("changed", b.part.name)


def records() -> None:
    r = Record(1, [Counted("r0"), Counted("r1")])
    s = copy.copy(r)
    s.n = 2
    print("copied", s.n, len(s.parts))
    del r
    print("deleted")


def pairs() -> None:
    p = Pair(Counted("left"), Counted("right"))
    left, _ = p
    print("pair", left.name)
    del p
    print("no pair", left.name)


def closures() -> Callable[[], str]:
    held = Counted("held")

    def inner() -> str:
        return held.name

    return inner


def generate() -> Iterator[Counted]:
    first = Counted("g first")
    yield first
    yield Counted("g second")


def dictionaries() -> None:
    d = {"a": Counted("da"), "b": Counted("db")}
    d["a"] = Counted("da2")
    print("set")
    taken = d.pop("b")
    print("popped", taken.name)
    d.clear()
    print("cleared")


def queue() -> None:
    q = deque([Counted("q0"), Counted("q1"), Counted("q2")], maxlen=3)
    q.append(Counted("q3"))
    print("appended", len(q))
    q.popleft()
    print("left", len(q))


@contextmanager
def managed(name: str) -> Iterator[Counted]:
    made = Counted(name)
    try:
        yield made
    finally:
        print("leaving", name)


def raises() -> None:
    raise Failure(Counted("in failure"))


def optional(flag: bool) -> None:
    x: Counted | None = None
    if flag:
        x = Counted("optional")
    print("optional", x is None)
    x = None
    print("gone?")


def loops(n: int) -> None:
    last = Counted("start")
    for i in range(n):
        if i % 2:
            continue
        last = Counted(f"i{i}")
        if i == 4:
            break
    print("loop", last.name)


def comprehension(n: int) -> None:
    names = [Counted(f"c{i}").name for i in range(n)]
    print(names)
    kept = [Counted(f"k{i}") for i in range(n)]
    print(len(kept))
    kept = [k for k in kept if k.name != "k1"]
    print("filtered", len(kept))


def swap() -> None:
    a, b = Counted("a"), Counted("b")
    a, b = b, a
    print("swapped", a.name, b.name)
    a = b
    print("same", a is b)


def deep(n: int) -> Counted:
    here = Counted(f"deep{n}")
    if n == 0:
        return here
    return deep(n - 1)


def main() -> None:
    n = len(sys.argv) + 2
    for step in (attributes, records, pairs, dictionaries, queue, swap):
        print(step.__name__)
        step()
    f = closures()
    print("closure", f())
    del f
    print("generators")
    for item in generate():
        print("item", item.name)
        if n == 99:
            break
    g = generate()
    print(next(g).name)
    del g
    print("managed")
    with managed("m") as m:
        print("with", m.name)
    print("raises")
    try:
        raises()
    except Failure as e:
        print("caught", e, e.what.name)
    print("optional")
    optional(n > 1)
    loops(n + 4)
    comprehension(n)
    print(deep(n).name)
    print(show(Counted("shown")))
    print("end", Counted.alive)


main()
print(Counted.alive)
