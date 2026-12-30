"""`TypedDict` with keys that can be missing, below another one, and in lists."""

import json
from typing import NotRequired, TypedDict


class Movie(TypedDict):
    """A film."""

    name: str
    year: int
    rating: NotRequired[float]


class Options(TypedDict, total=False):
    color: str | None
    size: int
    tags: list[str]


class Show(Movie):
    seasons: int
    cast: list[Movie]


m: Movie = {"name": "Alien", "year": 1979}
print(m, len(m), m["name"], m["year"] + 1)
m["year"] += 7
m["name"] = m["name"].upper()
print(m)
print("rating" in m, m.get("rating"), m.get("rating", 1.5))
m["rating"] = 8.5
print("rating" in m, m.get("rating"), m["rating"] / 2, m)
del m["rating"]
print(m)
for key in m:
    print(key)
for key, value in m.items():
    print(key, value)
print(list(m), list(m.values()), sorted(m.keys()))
other: Movie = {"year": 1986, "name": "ALIEN"}
print(m == other, other, m != {"name": "x", "year": 1})
print(json.dumps(m), json.dumps(other, indent=2))
o: Options = {}
print(o, len(o), bool(o))
o["size"] = 3
o["color"] = None
o["tags"] = []
o["tags"].append("a")
o["tags"] += ["b", "c"]
print(o, o["tags"][1], o["color"] is None)
s: Show = {"name": "Dark", "year": 2017, "seasons": 3, "cast": [m, {"name": "b", "year": 1}]}
print(s["cast"][0]["name"], s["cast"][1], s)
s["cast"][1]["year"] = 5
for each in s["cast"]:
    print(each["name"], each["year"])


def newest(movies: list[Movie]) -> Movie | None:
    best: Movie | None = None
    for movie in movies:
        if best is None or movie["year"] > best["year"]:
            best = movie
    return best


found = newest([m, other, {"name": "New", "year": 2025, "rating": 1.0}])
if found is not None:
    print(found["name"], found)


def make(name: str) -> Movie:
    return {"name": name, "year": len(name)}


print(make("abc"), Movie(name="x", year=3), Movie(year=4, name="y", rating=2.5))
copy = m.copy()
copy["name"] = "copy"
print(m["name"], copy["name"])
same = {**m, "year": 1}
print(same)
again: Movie = {**m, "year": 1}
print(again)
try:
    print(again["rating"])
except KeyError as e:
    print("missing", e)
print(sorted([m, other, again], key=lambda each: each["year"]))
names = {each["name"]: each for each in s["cast"]}
print(names)
