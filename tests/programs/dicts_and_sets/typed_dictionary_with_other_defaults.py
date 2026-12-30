"""`get`, `pop` and `setdefault` of a `TypedDict` with a default of another type."""

from typing import NotRequired, TypedDict


class Movie(TypedDict):
    name: str
    year: NotRequired[int]


movie: Movie = {"name": "a"}
print(movie.get("year", 0), movie.get("year", "none"), movie.get("name", None), movie.pop("year", None))
movie.update({"year": 5})
movie.update(year=6)
print(movie, movie.get("year", "none"), movie.pop("year", None), movie.setdefault("year", 9))
