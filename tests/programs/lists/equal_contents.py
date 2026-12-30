"""Nested lists, tuples, dictionaries and objects that are compared as a whole, and used as keys."""

import sys
from dataclasses import dataclass, field

ONE = len(sys.argv)
type Json = None | bool | int | float | str | list[Json] | dict[str, Json]


class Loud:
    """Says when it is asked."""

    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        print(f"<{self.name}>", end=" ")
        return isinstance(other, Loud) and other.name == self.name and self.name != "never"

    def __hash__(self) -> int:
        print(f"#{self.name}", end=" ")
        return len(self.name)


@dataclass(frozen=True)
class Box:
    loud: Loud
    number: int = 0


@dataclass
class Shelf:
    boxes: list[Box] = field(default_factory=list)
    names: dict[str, tuple[int, ...]] = field(default_factory=dict)
    remark: str | int | None = None


class Plain:
    pass


class Below(Plain):
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Below)

    def __hash__(self) -> int:
        return 1


def documents() -> None:
    a: Json = {"a": [1, 2.5, None, True, "x" * ONE], "b": {"c": [], "d": {}}, "e": -ONE}
    b: Json = {"a": [1, 2.5, None, True, "x"], "b": {"c": [], "d": {}}, "e": -1}
    print(a == b, a != b, [a] == [b], (a, 1) == (b, ONE))
    changed: list[Json] = [
        {"a": [1, 2.5, None, True, "x"], "e": -1, "b": {"d": {}, "c": []}},
        {"a": [1.0 * ONE, 2.5, None, 1, "x"], "b": {"c": [], "d": {}}, "e": -1.0},
        {"a": [1, 2.5, None, False, "x"], "b": {"c": [], "d": {}}, "e": -1},
        {"a": [1, 2.5, 0, True, "x"], "b": {"c": [], "d": {}}, "e": -1},
        {"a": [1, 2.5, None, True, "x", 1], "b": {"c": [], "d": {}}, "e": -1},
        {"a": [1, 2.5, None, True, "x"], "b": {"c": [], "f": {}}, "e": -1},
        {"a": [1, 2.5, None, True, "x"], "b": {"c": [], "d": []}, "e": -1},
        {"a": "x", "b": None, "e": -1},
        [a],
        None,
        "a",
        2**70,
    ]
    print([a == other for other in changed], [other == b for other in changed])
    print([changed.index(other) for other in changed], changed.count(b), b in changed)
    large: list[Json] = [2**70, {"n": 2**70 * ONE}]
    print(large == [2**70 * ONE, {"n": 2**70}], large == [2**70, {"n": 2**70 + ONE}], changed[-1] == large[0])


def objects() -> None:
    loud, never = Loud("one"), Loud("never")
    print(loud == loud, [loud] == [loud], (loud, 1) == (loud, ONE), {"a": loud} == {"a": loud})
    print(Box(loud) == Box(loud), Box(loud, 1) == Box(loud, 2), Box(Loud("one")) == Box(Loud("one")))
    print(never == never, [never] == [never], Box(never) == Box(never), [Box(never)] == [Box(never)])
    box = Box(never)
    print(box == box, [box] == [box], {box: 1}.get(box), {box: 1}.get(Box(never)))
    print({(1, loud): 1}.get((ONE, loud)), {(1, loud): 1}.get((ONE, Loud("one"))), {(1, loud): 1}.get((2, loud)))
    first = Shelf([Box(loud)], {"a": (1, 2)}, "x")
    print(first == Shelf([Box(loud)], {"a": (1, 1 + ONE)}, "x"), first == Shelf([Box(loud)], {"a": (1, 2)}, ONE))
    print(Shelf() == Shelf(), Shelf(remark=1) == Shelf(remark=ONE), Shelf(remark=None) == Shelf(remark=""))


def nothing_there() -> None:
    a, b = Loud("a"), Loud("b")
    some: list[Loud | None] = [a, None, b]
    print(some.count(None), some.index(None), None in some, [a] == [None], [None] == some[:1])
    boxes: list[Box | None] = [Box(a), None]
    print(boxes.count(None), boxes == [None, Box(a)], (Box(a), None) == (None, Box(a)))
    print((None, 1) == (some[0], 1), {"a": some[0]} == {"a": None})


def lengths(*all: Loud) -> None:
    print(all == all[:1], all[:1] == all, [*all] == [*all[:1]], all == (Loud("a"), Loud("c")))
    print(all == (Loud("a"),), all == (Loud("c"),), [all] == [all[:1]], () == all)


def places() -> None:
    plain, below = Plain(), Below()
    seen: set[Plain] = {plain, below, Plain()}
    print(plain in seen, Plain() in seen, Below() in seen, len(seen | {Below(), plain}))
    alone = {plain: "a", (other := Plain()): "b"}
    del alone[plain]
    print(plain in alone, alone[other], alone.get(plain), [key is other for key in alone])
    maybe: dict[Plain | None, int] = {None: 1, plain: 2}
    print(maybe[None], maybe[plain], maybe.get(other), None in maybe)


def rows() -> None:
    parts: dict[tuple[int, ...], str] = {(): "none", (1,): "one", (1, 2): "two"}
    print(parts[()], parts[(ONE,)], parts[tuple(range(1, 2 + ONE))], (2, 1) in parts, parts.get((1, 2, 3)))
    words = {tuple(["a", "b"] * ONE): 1, ("a",): 2}
    print(words[("a", "b")], ("b", "a") in words, words == {("a", "b"): 1, ("a",): 2})
    data = b"some bytes, and some more bytes" * ONE
    pieces: dict[bytes, int] = {}
    for start in range(len(data) - 3):
        pieces[data[start : start + 4]] = pieces.get(data[start : start + 4], 0) + 1
    print(pieces[b"some"], pieces[b" byt"], b"none" in pieces, len(pieces), pieces == dict(sorted(pieces.items())))
    mixed: dict[int | str | tuple[int, str], int] = {1: 1, "1": 2, (1, "1"): 3}
    print(mixed[ONE], mixed[str(ONE)], mixed[(ONE, str(ONE))], mixed.get("2"), mixed.get((1, "2")))
    nested = [[[(i, i * 0.5) for i in range(j)] for j in range(4)] for _ in range(3)]
    print(nested[0] == nested[1], nested[0] == nested[1][:3], nested[0][3] == [(0, 0.0), (1, 0.5), (2, 1.0 * ONE)])


documents()
objects()
nothing_there()
lengths(Loud("a"), Loud("b"))
places()
rows()
