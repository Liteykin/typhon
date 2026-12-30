"""What `dataclasses.replace` doesn't take, although `copy.replace` can."""
import dataclasses
from datetime import date
from types import SimpleNamespace
from typing import NamedTuple


class Pair(NamedTuple):
    a: int = 1


class Plain:
    x = 1


print(dataclasses.replace(Pair(), a=2))
print(dataclasses.replace(date(2026, 1, 2), day=2))
print(dataclasses.replace(SimpleNamespace(a=1), a=2))
print(dataclasses.replace(Plain(), x=2))
print(dataclasses.replace("text", x=2))
