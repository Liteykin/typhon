"""`|` between a `TypedDict` and a dictionary that is written out."""

from typing import TypedDict


class Shape(TypedDict):
    name: str
    size: int


def grow(shape: Shape) -> Shape:
    print(shape | {"name": "b", "size": shape["size"] + 1}, {"name": "z", "size": 0} | shape)
    return shape


print(grow({"name": "a", "size": 1}))
