"""A `TypedDict` that has the same key twice."""

from typing import TypedDict


class Twice(TypedDict):
    x: int
    x: str
