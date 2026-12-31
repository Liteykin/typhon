"""Changing an attribute in place asks for one place that has it, which an `Any` next to classes doesn't."""

from types import SimpleNamespace
from typing import Any


class Counted:
    def __init__(self) -> None:
        self.total = 5


def add(value: Any) -> None:
    value.total += 1
    print(value.total)


def show(value: Any) -> None:
    print(value)


add(Counted())
add(SimpleNamespace(total=2))
show(Counted)
