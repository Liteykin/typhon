"""`type(a) is type(b)` for two values that can be anything, in a program where classes are values too."""

from datetime import date
from typing import Any, NamedTuple


class Dog:
    pass


class Puppy(Dog):
    pass


class Name(str):
    pass


class Point(NamedTuple):
    x: int
    y: int


def same(a: Any, b: Any) -> tuple[bool, bool, bool, bool]:
    return type(a) is type(b), type(a) == type(b), type(a) is not type(b), type(a) != type(b)


def same_objects(a: object, b: object) -> tuple[bool, bool, bool, bool]:
    return type(a) is type(b), type(a) == type(b), type(a) is not type(b), type(a) != type(b)


def group(values: list[Any]) -> list[list[Any]]:
    """The values that follow each other and have the same type."""
    groups: list[list[Any]] = []
    for value in values:
        if groups and type(groups[-1][0]) is type(value):
            groups[-1].append(value)
        else:
            groups.append([value])
    return groups


pairs: list[tuple[str, Any, Any]] = [
    ("two ints", 3, 4), ("an int and a bool", 1, True), ("two bools", True, False), ("an int and a float", 1, 1.0),
    ("two texts", "a", "b"), ("a text and an int", "3", 3), ("None twice", None, None), ("None and an int", None, 0),
    ("lists of different items", [1], ["a"]), ("a list and a tuple", [1], (1,)), ("two tuples", (1, "a"), (2.5,)),
    ("two dictionaries", {1: 2}, {"a": "b"}), ("a set and a frozenset", {1}, frozenset({1})), ("bytes", b"a", b"b"),
    ("two dogs", Dog(), Dog()), ("a dog and a puppy", Dog(), Puppy()), ("two puppies", Puppy(), Puppy()),
    ("two names", Name("a"), Name("b")), ("a name and a text", Name("a"), "a"),
    ("two points", Point(1, 2), Point(3, 4)), ("a point and a tuple", Point(1, 2), (1, 2)),
    ("two dates", date(2026, 1, 2), date(2025, 3, 4)), ("a date and a text", date(2026, 1, 2), "2026-01-02"),
    ("two classes", Dog, Puppy), ("a class and int", Dog, int), ("a class and its object", Dog, Dog()),
]
for text, a, b in pairs:
    print(text, same(a, b), same(b, a), same_objects(a, b) == same(a, b))

print(group([1, 2, "a", "b", None, None, 2.5, True, False]))

# One side can be known, and a class can be compared with that of a value.
kind: Any = int
first: Any = pairs[0][1]
print(type(first) is int, type(first) is kind, type(first) is type(5), type(first) is type("a"))
