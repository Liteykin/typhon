"""Sets and dictionaries combined with themselves, with large ints, and with keys whose hash or equality fails."""

import sys
from collections.abc import Callable

few = len(sys.argv)
large = 2 ** (70 * few)


def said(*values: object) -> None:
    print(*(repr(value) for value in values), sep="; ")


# With themselves.
some = {3, 1, large, -large}
same = some
said(some & same == some, some | same == some, some - same, some ^ same)
said(some <= same, some < same, some.isdisjoint(same))
some &= same
said(len(some), large in some)
some |= same
some -= same
said(some, len(some), some.isdisjoint(same))
some.add(large)
some ^= same
said(some)
some.update({large, 5}, {large + 1, 5})
said(sorted(some), some.pop() in (5, large, large + 1), len(some))

# A small one against a much larger one, and the other way around.
small, big = {1, large}, {large, *range(100)}
said(sorted(small & big), sorted(big & small), small - big, len(big - small))
said(len(small ^ big), small <= big, big >= small)
small -= big
said(small)
small = {1, large, 1000}
small &= big
said(sorted(small))
big -= {large, 3}
said(len(big), large in big)
big ^= {large, 4}
said(len(big), large in big, 4 in big)
big.difference_update(range(10, 90))
said(sorted(big))
big.intersection_update({large, 5, 7}, [5, large])
said(sorted(big))
big.symmetric_difference_update({5, 6})
said(sorted(big))

# Dictionaries with large keys and values.
first = {few: large, large: 1, 2: large + 1}
second = {large: large + 2, 3: 4}
both = first | second
said(both, both[large], len(both))
first |= second
second.update(first)
said(first == both, second == both, list(second), second.popitem(), second.popitem(), len(second))
second.clear()
second.update(both)
said(second, second.pop(large), second.pop(large, few), second.setdefault(large, large), second[large])
copied = dict(both)
del both[large]
said(copied[large], len(copied), len(both), copied.copy() == copied, {**copied, large: 0}[large])


class Odd:
    def __init__(self, number: int, fails: str = "") -> None:
        self.number = number
        self.fails = fails

    def __hash__(self) -> int:
        if self.fails == "hash":
            raise ValueError(f"no hash for {self.number}")
        return self.number % 4

    def __eq__(self, other: object) -> bool:
        if self.fails == "equal" or isinstance(other, Odd) and other.fails == "equal":
            raise ValueError("not equal")
        return isinstance(other, Odd) and other.number == self.number

    def __repr__(self) -> str:
        return f"Odd({self.number})"


def ask(*asks: Callable[[], object]) -> None:
    for question in asks:
        try:
            print(question(), end="; ")
        except (ValueError, KeyError) as error:
            print(type(error).__name__, error, end="; ")
    print()


one, two, five = Odd(1), Odd(2), Odd(5)
bad = Odd(9, "equal")
objects, others = {one, two, five}, {two, Odd(3)}
ask(lambda: objects & others, lambda: objects - others, lambda: len(objects | others), lambda: len(objects ^ others))
broken = {bad}
ask(lambda: objects | broken, lambda: objects & broken, lambda: objects - broken, lambda: objects ^ broken)
ask(lambda: objects <= broken, lambda: broken <= objects, lambda: broken == {one}, lambda: objects.isdisjoint(broken))
ask(lambda: objects.update(broken), lambda: objects.difference_update(broken))
ask(lambda: objects.intersection_update(broken))
ask(lambda: objects.symmetric_difference_update(broken), lambda: objects.add(Odd(7, "hash")))
ask(lambda: Odd(7, "hash") in objects)
ask(lambda: objects.discard(Odd(7, "hash")), lambda: objects.remove(Odd(8)), lambda: len(objects))
table = {one: 1, two: 2, five: 5}
ask(lambda: table | {bad: 1}, lambda: table.update({bad: 1}), lambda: table.pop(bad))
ask(lambda: table.get(bad), lambda: table[bad])
ask(lambda: table == {bad: 1, two: 2, five: 5}, lambda: table.setdefault(bad, 1), lambda: dict.fromkeys([one, bad]))
ask(lambda: {one: 1, bad: 2}, lambda: {one, bad}, lambda: table.setdefault(Odd(6, "hash"), 1), lambda: table)
