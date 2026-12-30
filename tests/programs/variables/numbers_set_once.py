"""Numbers that are the same wherever they are read, and some that only seem so."""

import sys
from dataclasses import dataclass, field

ONE = len(sys.argv)
STEPS = (-33, 7, 33)
PAIR = ((1, 2.5), (3, 4.5))
FLAGS = (True, False)
LARGEST = (2**63 - 1, -(2**63), 0)
limit = 10
rounds = 0


@dataclass
class Box:
    size: int = 3
    is_open: bool = True
    count: int = 0
    items: list[int] = field(default_factory=lambda: [7, 7, 7, 7])


@dataclass
class Rare:
    number: int = 5

    def grow(self) -> None:
        self.number *= 2**40


def through(start: int) -> int:
    total = 0
    for step in STEPS:
        total += start + step
    for number, weight in PAIR:
        total += number * int(weight * 2)
    return total + (STEPS[ONE] if FLAGS[0] else 0) - (STEPS[-1] if FLAGS[1] else 1)


def edges(x: int) -> list[int]:
    return [x + LARGEST[0], x + LARGEST[1], LARGEST[0] - LARGEST[1], -LARGEST[1], abs(LARGEST[1])]


def next_round() -> int:
    global rounds
    rounds += 1
    return rounds * limit


def raise_limit(by: int) -> None:
    global limit
    if by > 100:
        limit = by


def look(box: Box) -> tuple[int, bool, int]:
    return box.size * 2 + len(box.items), box.is_open, sum(box.items) + box.items[-ONE] + box.count


def late() -> int:
    return LATE + 1


print(through(1), through(2**62), edges(ONE))
boxes = [Box(), Box()]
print([look(box) for box in boxes])
boxes[1].items.append(8)
boxes[0].is_open = False
print([look(box) for box in boxes])
print(next_round(), next_round())
raise_limit(5)
print(next_round())
raise_limit(500)
print(next_round())
rare = Rare()
print(rare.number + 1)
rare.grow()
print(rare.number + 1)
rare.grow()
print(rare.number + 1, rare.number - rare.number, rare == Rare(5 * 2**80), rare == Rare())
LATE = 41
print(late())
