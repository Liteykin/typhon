"""`==` between objects of the library and those of a class with an own `__eq__`: whoever is on the
left is asked first, and a class of the library leaves the answer to the other side.
"""

import sys
from argparse import Namespace
from collections import Counter, OrderedDict, deque
from datetime import date, datetime, timedelta, timezone
from decimal import Decimal
from fractions import Fraction
from ipaddress import IPv4Address
from pathlib import Path
from uuid import UUID

n = len(sys.argv)
asked = 0


class Always:
    def __eq__(self, other: object) -> bool:
        global asked
        asked += 1
        return True


class Never:
    def __eq__(self, other: object) -> bool:
        global asked
        asked += 1
        return False


class Money:
    def __init__(self, amount: Decimal) -> None:
        self.amount = amount

    def __eq__(self, other: object) -> bool:
        if isinstance(other, Money):
            return self.amount == other.amount
        return isinstance(other, Decimal) and self.amount == other


class Day:
    def __init__(self, date: date) -> None:
        self.date = date

    def __eq__(self, other: object) -> bool:
        return self.date == (other.date if isinstance(other, Day) else other)


def prices(value: Decimal | int, price: Money) -> None:
    print(value == price, price == value, value != price, price in [value], value in (7, price))


def days(value: date | None, day: Day) -> None:
    print(value == day, day == value, value != day, value in (None, day), value in [day])


prices(Decimal("9.99"), Money(Decimal("9.99")))
prices(Decimal("9.98"), Money(Decimal("9.99")))
prices(n, Money(Decimal(n)))
days(date(2024, 1, n), Day(date(2024, 1, 1)))
days(date(2024, 1, 2), Day(date(2024, 1, 1)))
days(None, Day(date(2024, 1, 1)))

type Some = (
    Fraction | Decimal | datetime | timedelta | timezone | UUID | Path | IPv4Address | Namespace | complex | int | None
)
type Other = Always | Never


def compare(value: Some, other: Other) -> None:
    print("", value == other, other == value, value != other, value in [other], value in (other,), asked)


for other in [Always(), Never()]:
    print(type(other).__name__)
    compare(Fraction(n, 2), other)
    compare(Decimal(n), other)
    compare(datetime(2024, 1, n), other)
    compare(timedelta(n), other)
    compare(timezone(timedelta(hours=n)), other)
    compare(UUID(int=n), other)
    compare(Path("a"), other)
    compare(IPv4Address(n), other)
    compare(Namespace(a=n), other)
    compare(complex(n, 1), other)
    compare(n, other)
    compare(None, other)


def groups(counts: Counter[str] | None, items: deque[int] | None, order: OrderedDict[str, int] | None) -> None:
    always, never = Always(), Never()
    print(counts == always, always == counts, counts == never, never == counts, asked)
    print(items == always, always == items, items == never, never == items, asked)
    print(order == always, always == order, order == never, never == order, asked)


groups(Counter("aab"), deque([n]), OrderedDict(a=n))
groups(None, None, None)

# A complex number without a second part is equal to a real one.
decimals: list[complex | Decimal] = [complex(n, 0), complex(n, 1), complex(0.5, 0), Decimal("0.5")]
for number in decimals:
    print(Decimal(n) == number, number == Decimal("0.5"), number != Decimal(n), decimals.index(number), end=" ")
fractions: list[complex | Fraction] = [complex(n, 0), complex(n, 1), complex(0.5, 0), Fraction(1, 2)]
for part in fractions:
    print(Fraction(n) == part, part == Fraction(1, 2), part != Fraction(n), fractions.index(part), end=" ")
print(Decimal(1) == complex(n, 0), Fraction(n) == complex(n, 0), complex(n, 0) == Decimal(1), Fraction(1) == 1j)
