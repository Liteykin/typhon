"""An object gets the memory of one that went away. Nothing of the old one may be left in the new one, whatever class
each of them has, and memory goes back to where its size belongs."""

import sys
from dataclasses import dataclass

ONE = len(sys.argv)


@dataclass
class Count:
    count: int
    share: float
    uses: int = 0


@dataclass
class Weight:
    """The same size as a `Count`, with a float where that has an int."""

    weight: float
    number: int
    uses: int = 0


@dataclass
class Label:
    text: str
    below: "Label | None"
    uses: int = 0


@dataclass
class Holder:
    count: Count | None = None
    weight: Weight | None = None
    label: Label | None = None


def in_turns(rounds: int) -> None:
    """One after the other is in the same place, and each is read right before it goes away."""
    holder = Holder()
    whole, part = 0, 0.0
    for i in range(rounds * ONE):
        holder.count = Count(i, i * 0.5)
        holder.count.uses += i
        whole += holder.count.count + holder.count.uses
        holder.count = None
        holder.weight = Weight(i * 0.25, i)
        holder.weight.uses += 1
        part += holder.weight.weight
        whole += holder.weight.number + holder.weight.uses
        holder.weight = None
        holder.label = Label(str(i), None)
        holder.label.uses += 2
        whole += len(holder.label.text) + holder.label.uses
        whole += 1 if holder.label.below is None else 1000
        holder.label = None
    print(whole, part)


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name
        self.uses = 0


class Wide(Shape):
    """Larger than what its variable says."""

    def __init__(self, name: str) -> None:
        super().__init__(name)
        self.first = 1
        self.second = 2
        self.third = name + "3"


def by_base(rounds: int) -> None:
    kept: list[Shape] = []
    for i in range(rounds * ONE):
        shape: Shape = Wide(f"w{i}") if i % 2 else Shape(f"s{i}")
        shape.uses += i
        if i % 5 == 0:
            kept.append(shape)
    names = [shape.name + (shape.third if isinstance(shape, Wide) else "") for shape in kept]
    print(" ".join(names), sum(shape.uses for shape in kept))


@dataclass
class Large:
    number: int
    uses: int = 0


def large_numbers(rounds: int) -> None:
    """What doesn't fit into an object is somewhere else, and goes away with it."""
    total = 0
    for i in range(rounds * ONE):
        large = Large(10**20 + i if i % 2 else i)
        large.uses += 1
        kept = [large]
        total += kept[0].number + large.uses
    print(total)


def third(part: str) -> str:
    text = part + str(ONE)
    return text[3]


def characters() -> None:
    """Where the characters of a text are is remembered by its address, and the next text gets the same."""
    print(third("äöüäöüäöü"), third("abcdefghijklmä"), third("äbcdefghijklm"), third("äöbcdefghijklm"))


def length(size: int) -> int:
    text = "a" * (size * ONE)
    return text.count("a")


def all_sizes() -> None:
    """Small ones come from pieces of a few sizes, and large ones from the system. If a piece gets to the wrong place,
    two texts are in the same memory."""
    good, kept = 0, [""]
    for size in [*range(1, 80), *range(985, 1400), 5000]:
        old = [letter * (size * ONE) for letter in "abcdef"]
        good += len(set(old)) + length(size) - size
        old = []
        kept = [letter * (size * ONE + 16) for letter in "klmnop"] + kept[:20]
        small = [letter * 2 * ONE for letter in "klmnop"]
        good += sum(len(set(text)) for text in kept) + len(set(small))
    print(good)


@dataclass
class Ring:
    name: str
    next: "Ring | None" = None


def shared_and_in_a_circle(rounds: int) -> None:
    """Objects lose some owners first, and some of them can only be found by a search."""
    names = 0
    for i in range(rounds * ONE):
        first = Ring(f"a{i}")
        second = Ring(f"b{i}", first)
        both = [first, second, first]
        if i % 3:
            first.next = second
        both.pop()
        at: Ring | None = both[0]
        for _ in range(3):
            if at is not None:
                names += len(at.name)
                at = at.next
    print(names)


in_turns(100)
by_base(40)
large_numbers(30)
characters()
all_sizes()
shared_and_in_a_circle(20_000)
