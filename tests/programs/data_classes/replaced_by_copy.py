"""The `replace` of `copy`, which takes more than the one of `dataclasses`."""


import copy
import dataclasses
from dataclasses import dataclass, replace
from datetime import date, datetime, timezone
from types import SimpleNamespace
from typing import NamedTuple


class Pair(NamedTuple):
    a: int = 1


@dataclass
class Point:
    x: int = 0


class Plain:
    x = 1


print(copy.replace(Pair(), a=4), copy.replace(date(2026, 1, 2), day=3), copy.replace(SimpleNamespace(a=1), b=2))
print(replace(Point(), x=4), copy.replace(Point(), x=5), dataclasses.replace(Point(1)))
moment = copy.replace(datetime(2026, 1, 2, 3, 4), hour=5)
print(moment, copy.replace(moment, tzinfo=timezone.utc), copy.replace(moment.time(), minute=1))
