"""What a value is for says which types it can have, and unions of classes and tuples."""

from dataclasses import dataclass


class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value


def twice[T](x: T) -> list[T]:
    return [x, x]


def show(box: Box[float | None]) -> None:
    print(box.value)


# The arguments alone would say `Box[int]`.
box: Box[int | str] = Box(1)
box.value = "a"
print(box.value)
empty: Box[int | None] = Box(None)
print(empty.value)
empty.value = 5
print(empty.value)
show(Box(1.5))
show(Box(None))
boxes: list[Box[int | str]] = [Box(1), Box("b")]
print([box.value for box in boxes])
numbers: list[int | str] = twice(1)
numbers.append("c")
print(numbers)
holes: list[int | None] = twice(None)
print(holes)


@dataclass(frozen=True)
class Key:
    code: int


@dataclass(frozen=True)
class Click:
    x: int
    y: int


# Whatever all of them can be is a key.
seen: dict[Key | Click | str, int] = {}
events: list[Key | Click | str] = [Key(1), Click(1, 2), "undo", Key(1), "undo", Click(2, 1)]
for event in events:
    seen[event] = seen.get(event, 0) + 1
print(seen, Key(1) in seen, Click(1, 1) in seen, "undo" in seen)
both: set[Key | Click] = {Key(1), Click(1, 2), Key(1)}
print(len(both), Key(1) in both)

# Tuples with different types, but as many parts.
for name, start in [("debug", False), ("level", 3)]:
    print(name, start)
pairs: list[tuple[str, int] | tuple[str, str]] = [("a", 1), ("b", "c")]
for left, right in pairs:
    print(left, right, isinstance(right, int))
print([right for _, right in pairs])
one, two = pairs[1]
print(one, two)
