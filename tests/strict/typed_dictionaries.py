"""What strict mode knows about a `TypedDict`: keys that have to be there are there."""

from typing import NotRequired, TypedDict


class Movie(TypedDict):
    name: str
    rating: float
    note: NotRequired[str]


def best(movies: list[Movie]) -> str:
    name, highest = "", 0.0
    for movie in movies:
        if movie["rating"] > highest:
            name, highest = movie["name"], movie["rating"]
    return name


def show(movie: Movie) -> str:
    return movie["name"] + movie.get("note", "")


movies: list[Movie] = [{"name": "Alien", "rating": 8.5}, {"name": "Dark", "rating": 8.7, "note": "!"}]
movies[0]["rating"] += 0.5
print(best(movies), [show(movie) for movie in movies])
