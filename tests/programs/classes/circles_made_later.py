"""Circles through objects that can't be changed themselves, and through what is only added to."""

from collections.abc import Callable
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Fixed:
    """Its attributes are set once, but the list in one of them can still get the object itself."""

    number: int
    others: "list[Fixed]" = field(default_factory=list)
    before: "Fixed | None" = None


class Told:
    """It tells others about itself before it is complete."""

    def __init__(self, number: int, known: "list[Told]") -> None:
        self.number = number
        known.append(self)
        self.known = known


class Maker:
    """It keeps a function that knows it."""

    def __init__(self, number: int) -> None:
        self.number = number
        self.next: Callable[[], int] = lambda: self.number + 1


class Entry:
    def __init__(self, number: int) -> None:
        self.number = number
        self.by_name: dict[str, Entry] = {}
        self.group: tuple[Entry, ...] = ()
        self.friends: set[Entry] = set()


def fixed(number: int) -> int:
    first = Fixed(number)
    second = Fixed(number + 1, first.others, first)
    first.others.append(second)
    return len(second.others) + first.others[0].number


def told(number: int) -> int:
    known: list[Told] = []
    return sum(Told(number + i, known).number for i in range(3)) + len(known[0].known)


def makers(number: int) -> int:
    return Maker(number).next()


def entries(number: int) -> int:
    a, b = Entry(number), Entry(number + 1)
    a.by_name.setdefault("b", b)
    b.by_name.update({"a": a, "b": b})
    a.group = (a, b, a)
    b.group = a.group + (b,)
    a.friends.add(b)
    b.friends |= {a, b}
    popped = a.by_name.pop("b")
    return len(b.group) + len(popped.friends) + len(a.friends)


print(sum(fixed(i) for i in range(12_000)))
print(sum(told(i) for i in range(12_000)))
print(sum(makers(i) for i in range(12_000)))
print(sum(entries(i) for i in range(12_000)))
