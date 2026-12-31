"""An `__eq__` that compares the name of the type, next to numbers, texts, members and other classes."""

import sys
from enum import Enum
from fractions import Fraction


class Color(Enum):
    RED = 1


class Named:
    def __init__(self, number: int) -> None:
        self.number = number

    def __eq__(self, other: object) -> bool:
        return type(other).__name__ == type(self).__name__ and isinstance(other, Named) and other.number == self.number


class Below(Named):
    pass


class Label:
    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        return self.number

    def __eq__(self, other: object) -> bool:
        if type(other).__name__ != "Label":
            return NotImplemented
        assert isinstance(other, Label)
        return other.number == self.number


class Twin:
    """All of them are equal."""

    def __eq__(self, other: object) -> bool:
        return self.__class__.__name__ == other.__class__.__name__


type AnyNamed = Named | int | str | None
type AnyLabel = Label | int | str | Color | None
type AnyTwin = Twin | Named | int


def look_for_named(items: list[AnyNamed], wanted: AnyNamed) -> None:
    print(wanted in items, items.count(wanted), items == [wanted], (wanted, 1) == (items[0], 1), wanted == items[0])


def look_for_label(items: list[AnyLabel], wanted: AnyLabel) -> None:
    print(wanted in items, items.count(wanted), items == [wanted], (wanted, 1) == (items[0], 1), wanted == items[0])
    print({wanted: 1}.get(items[0]), len({wanted, *items}))


def look_for_twin(items: list[AnyTwin], wanted: AnyTwin) -> None:
    print(wanted in items, items.count(wanted), items == [wanted], (wanted, 1) == (items[0], 1), wanted == items[0])


def look_for_fraction(items: list[Fraction | Label], wanted: Fraction | Label) -> None:
    print(wanted in items, items.count(wanted), items == [wanted], wanted == items[0])


n = len(sys.argv)
some_named: list[AnyNamed] = [Named(n), Below(n), n, "Named", None, Named(2)]
for named in some_named:
    for item in some_named:
        look_for_named([named, item], item)
        look_for_named([named], item)
labels: list[AnyLabel] = [Label(n), Label(2), n, "Label", None, Color.RED]
for label in labels:
    for other_label in labels:
        look_for_label([label, other_label], other_label)
        look_for_label([label], other_label)
twins: list[AnyTwin] = [Twin(), Twin(), Named(n), n]
for twin in twins:
    for other_twin in twins:
        look_for_twin([twin, other_twin], other_twin)
        look_for_twin([twin], other_twin)
numbers: list[Fraction | Label] = [Fraction(n), Label(n)]
for number in numbers:
    for other_number in numbers:
        look_for_fraction([number], other_number)
