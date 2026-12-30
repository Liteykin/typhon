"""`**rest` for a `TypedDict`, and a `|` with several types for one name."""

from typing import Any, TypedDict


class Movie(TypedDict):
    name: str
    year: int


def first(movie: Movie) -> str:
    match movie:
        case {"name": name, **rest}:
            return f"{name} {rest}"
    return ""


def second(numbers: dict[str, int]) -> int:
    match numbers:
        case {"a": int(n) | str(n)}:
            return n
        case {"b": 1 as n} | {"c": n}:
            return n + "x"
    return 0


print(first({"name": "Alien", "year": 1979}), second({"a": 1}))


def of_several(thing: Any) -> object:
    match thing:
        case {"a": 1, **others}:
            return others
        case {1: one}:
            return one
    return None


letters: dict[str, Any] = {"a": 1}
numbers: dict[int, Any] = {1: 5}
print(of_several(letters), of_several(numbers))
