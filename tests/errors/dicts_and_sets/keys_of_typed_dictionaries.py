"""Dictionaries that don't fit their `TypedDict`."""

from typing import NotRequired, TypedDict


class Base(TypedDict):
    a: int


class More(Base):
    b: NotRequired[str]


one: More = {"a": 1, "a": 2}
other: More = {"b": "x"}
