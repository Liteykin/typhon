"""A `TypedDict` with a base that isn't one, and calls that don't fit its keys."""

from typing import NotRequired, TypedDict


class Plain:
    pass


class Odd(TypedDict, Plain):
    x: int


class Shape(TypedDict):
    name: str
    size: NotRequired[int]


def f(shape: Shape, key: str, other: dict[str, int]) -> None:
    shape.get()
    shape.get("name", "a", "b")
    shape.get(key)
    shape.setdefault("size")
    shape.setdefault("size", "a")
    shape.pop("name")
    shape.clear()
    shape.popitem()
    shape.update(other)
    shape.update(size="a", **other)
    shape.update({"nothing": 1})
    print({**shape, "size": "a"}, {key: 1, **shape})
    both: Shape = {**other}
    more: Shape = {key: "a"}
    print(both, more)


print(Shape(name="a", name="b"), Shape(name="a", size=1, colour=2), Shape("a"), Shape({"name": 1}))
