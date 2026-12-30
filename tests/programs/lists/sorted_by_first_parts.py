"""Keys that start with numbers or texts, and go on with something else."""

import sys
from dataclasses import dataclass
from typing import NamedTuple


class Move(NamedTuple):
    start: int
    end: int
    piece: str


@dataclass(order=True)
class Weight:
    grams: int
    name: str


def moves(count: int) -> list[Move]:
    return [Move(at * 7 % 5, at * 3 % 4, "QRB"[at % 3]) for at in range(count)]


def by_value(all: list[Move], width: int) -> None:
    keyed = [((move.start * 5 + move.end) % width, move) for move in all]
    print([(value, *move) for value, move in sorted(keyed)])
    print([(value, *move) for value, move in sorted(keyed, reverse=True)])
    # Equal keys stay in the order in which they came, also if the largest comes first.
    places = list(range(len(all)))
    print(sorted(places, key=lambda at: keyed[at]))
    print(sorted(places, key=lambda at: keyed[at], reverse=True))
    print(max(keyed), min(keyed))


def by_text(names: list[str]) -> None:
    keyed = [(name[:1], len(name) % 2, Weight(len(name), name)) for name in names]
    print([key[2].name for key in sorted(keyed)])
    print([key[2].name for key in sorted(keyed, reverse=True)])


def by_float(numbers: list[float]) -> None:
    keyed = [(number, [at % 3, at % 2]) for at, number in enumerate(numbers)]
    print(sorted(keyed))
    print(sorted(keyed, reverse=True))


def letters(texts: list[str]) -> None:
    for text in texts:
        print(text.swapcase(), text.casefold(), text.swapcase().swapcase() == text)


count = int(sys.argv[1]) if len(sys.argv) > 1 else 12
for width in (1, 2, 5, 100):
    by_value(moves(count), width)
by_value(moves(count * 10), 3)
by_text("pear fig plum apple fig banana avocado peach bean pea".split() * (count // 6))
by_float([0.0, -0.0, 1.5, -1.5, 0.0, 1.5, -0.0, 1e300][: count - 4])
letters(["", "rnbqkbnr\nPPPP.. 12", "aZ@[`{", "Straße", "ǅ ﬁ İ", "éÀ a"])
