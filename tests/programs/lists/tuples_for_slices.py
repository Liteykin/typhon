"""A slice gets the parts of a tuple, some of which are `None`."""

from collections.abc import Callable
from typing import Any


class Point:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return f"Point({self.x})"


# Numbers and texts


numbers: list[int | None] = [1, 2, 3]
numbers[1:2] = (None, 4)
numbers[0:0] = None, 5
print(numbers)
numbers[::2] = (None, 7, None)
print(numbers)
numbers[1:2] = (*numbers, None)
print(numbers)
numbers[1:-1] = (None, 1) + (2, None)
numbers[:1] = (None,) * 3
print(numbers)
numbers[1:3] = ()
print(numbers)
numbers[-1:] = (8, None) if numbers else (None, 9)
print(numbers)

several: list[int | str | None] = [0, 5]
several[1:2] = (None, "q", 3)
print(several)

sizes: list[float | None] = [1.0, 2.0]
sizes[1:] = (None, None, 2.5)
print(sizes)

flags: list[bool | int | None] = [1]
flags[1:] = (None, True, 2, False)
print(flags)

texts: list[str | None] = ["x"]
texts[0:1] = ("a", None)
texts[len(texts) :] = None, "b" * len(texts)
print(texts)


# Objects, tuples and lists


points: list[Point | None] = [Point(1)]
points[1:1] = (Point(2), None)
points[:1] = (None, Point(3), None)
print(points)

mixed: list[Point | str | None] = []
mixed[0:1] = (None, Point(1), "a")
print(mixed)

pairs: list[tuple[int, str | None] | None] = []
pairs[:] = ((1, None), None, (2, "a"))
print(pairs)

lists: list[list[int] | None] = [None]
lists[:0] = ([], None, [1])
if lists[0] is not None:
    lists[0].append(5)
print(lists)

anything: list[Any] = [1]
anything[1:] = (None, 1, "a", Point(2))
objects: list[object] = [1]
objects[1:] = (None, 1.5, "a", (None, 2))
print(anything, objects)

functions: list[Callable[[int], int] | None] = []
functions[:] = (None, lambda x: x + 1)
print([function(2) if function else 0 for function in functions])


# In other places


class Box:
    def __init__(self) -> None:
        self.items: list[str | None] = ["z"]
        self.by_name: dict[str, list[int | None]] = {"a": [1]}


box = Box()
box.items[:0] = (None, "a")
box.items[-1:] = None, "b", None
box.by_name["a"][1:] = (None, 3)
print(box.items, box.by_name)


def give(both: tuple[int | None, str]) -> list[int | str | None]:
    new: list[int | str | None] = [1, 2]
    new[1:] = both
    return new


print(give((None, "a")), give((1, "b")))
