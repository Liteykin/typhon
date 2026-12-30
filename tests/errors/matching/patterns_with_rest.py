"""`**rest` for a `TypedDict`, and a `|` with several types for one name."""

from typing import TypedDict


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
