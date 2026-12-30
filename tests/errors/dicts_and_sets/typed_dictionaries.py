"""Missing, unknown and wrong keys of a `TypedDict`."""

from typing import Any, Literal, NotRequired, Required, TypedDict


class Movie(TypedDict):
    name: str
    year: int
    rating: NotRequired[float]


class Show(Movie, total=False):
    seasons: Required[int]
    kind: Literal["drama", "comedy"]


class Song(TypedDict):
    name: str
    length: int


a: Movie = {"name": "x"}
b: Movie = {"name": "x", "yeer": 1}
c: Movie = {"name": "x", "year": "1"}
d: Movie = {"name": "x", "year": 1}
print(d["nme"], d['yaer'])
d["name"] = 5
del d["year"]
del d["rating"]
d.pop("name")
d.clear()
d.get("ratng")
key = input()
d[key] = 5
print(d[key])
e = Movie(name="x", yer=1)
f = Movie(d)
show: Show = {"name": "x", "year": 1, "seasons": 1, "kind": "drma"}
print(isinstance(d, Movie))


def first(movie: Movie) -> str:
    return movie["name"]


first(show)
first({"name": "x", "year": 1, "seasons": 3})
g: dict[str, int | str] = d
d.update({"name": 3})
d.update(nam="x")


def both(either: Movie | Song) -> None:
    print(either["name"], either["length"])
    print(either["size"])
    either["name"] = 5
    either["length"] = 5
    del either["name"]
    either["name"] += "!"
    either["size"] = 5
    if "length" in either:
        print(either["length"], either["year"])


def lists(either: list[int] | list[str], fixed: list[int] | tuple[int, ...]) -> None:
    either[0] = 5
    fixed[0] = 5


def several(either: Movie | dict[str, int]) -> None:
    either["rating"] = 5
    either.clear()


class Base(TypedDict):
    x: int


class Other(Base):
    x: str


class Endless(TypedDict):
    x: list["Endless"]


def anything(x: Any) -> None:
    x["name"] = "new"


anything(d)
