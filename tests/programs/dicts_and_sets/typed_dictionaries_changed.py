"""`pop`, `setdefault`, `update` and `del` for a `TypedDict`, and tests of its keys."""

from dataclasses import dataclass
from typing import NotRequired, TypedDict


class User(TypedDict):
    name: str
    email: str | None
    age: NotRequired[int]
    tags: NotRequired[list[str]]


def show(u: User) -> str:
    if u["email"] is not None:
        return u["name"] + " " + u["email"].lower()
    if "age" in u:
        return f"{u['name']} is {u['age'] + 1}"
    email = u["email"]
    return u["name"] if email is None else email


users: list[User] = [
    {"name": "a", "email": "A@B"}, {"name": "b", "email": None, "age": 3}, {"name": "c", "email": None}
]
print([show(u) for u in users])
u = users[1]
print(u.pop("age"), u, u.pop("age", 7), u.setdefault("age", 9), u)
u.setdefault("tags", []).append("x")
print(u, u.get("tags", []), users[2].get("tags", []))
u.update({"name": "new", "email": "e"})
print(u)
u.update(name="newer")
u.update(users[0])
print(u)
v = u | {"name": "v"}
print(v, u["name"])
u |= {"age": 100}
print(u)
plain = dict(u)
print(plain, type(u).__name__)


class Movie(TypedDict):
    name: str
    year: int


m: Movie = {"name": "x", "year": 1}
same = {**m, "year": 2}
print(same)
d: dict[str, int | str] = {"a": 1}
e = {**d, "b": "x"}
print(e)
f: dict[str, int | str | float] = {**d, "b": 1.5}
print(f)
g: dict[str, list[int] | str] = {"a": [1], "b": "x"}
h: dict[str, list[int] | str | None] = {**g, "c": None, **g}
print(h, len(h))
t = {**m, "more": [1]}
print(t)


class Point(TypedDict):
    x: int
    y: int


@dataclass
class Line:
    a: Point
    b: Point

    def length(self) -> int:
        return abs(self.a["x"] - self.b["x"]) + abs(self.a["y"] - self.b["y"])


line = Line({"x": 1, "y": 2}, {"x": 4, "y": 6})
print(line, line.length())
line.a["x"] += 10
print(line.a, line == Line({"x": 11, "y": 2}, {"x": 4, "y": 6}))
for p in (line.a, line.b):
    match p:
        case {"x": 11, "y": y}:
            print("eleven", y)
        case {"x": x, "y": y}:
            print("other", x, y)
total = 0
for p in [line.a, line.b]:
    for key in p:
        total += p[key]
print(total, {k: v * 2 for k, v in line.a.items()}, max(line.a.values()))
q: Point | None = None
print(q)
q = {"x": 1, "y": 1}
print(q["x"])
points: dict[str, Point] = {"o": {"x": 0, "y": 0}}
points["p"] = {"x": 1, "y": 0}
points["o"]["y"] = 5
print(points)
