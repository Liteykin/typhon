"""`json.loads` straight into a `TypedDict`, with others and lists inside."""

import json
from typing import Any, NotRequired, TypedDict


class Place(TypedDict):
    city: str
    zip: NotRequired[str]


class User(TypedDict):
    name: str
    age: int
    place: Place
    tags: list[str]
    score: NotRequired[float | None]


text = '{"name": "Ada", "age": 36, "place": {"city": "London"}, "tags": ["x", "y"]}'
user: User = json.loads(text)
print(user, user["place"]["city"], user["tags"][1], user.get("score"))
users: list[User] = json.loads("[" + text + "," + text[:-1] + ', "score": null}]')
print(len(users), users[1], "score" in users[1], json.dumps(users))
thing: Any = user
print(thing["name"], thing, len(thing), "age" in thing, thing == user)
print(json.dumps(thing, indent=1, sort_keys=True))


class Address(TypedDict):
    street: str
    number: int | None


class Person(TypedDict):
    name: str
    home: Address
    work: NotRequired[Address]
    friends: "list[Person]"
    scores: dict[str, float]
    tags: list[str]
    extra: dict[str, list[int]]


text = """{"name": "Ada", "home": {"street": "A", "number": 1}, "friends": [
{"name": "Bob", "home": {"street": "B", "number": null}, "work": {"number": 5, "street": "W"}, "friends": [],
 "scores": {"x": 1.5}, "tags": ["a"], "extra": {"k": [1, 2]}}], "scores": {}, "tags": [], "extra": {}, "age": "5.5", "more": "x"}"""
p: Person = json.loads(text)
print(p)
print(p["friends"][0]["work"]["street"] if "work" in p["friends"][0] else "-")
print(p["home"]["number"], p["friends"][0]["home"]["number"], p["friends"][0]["extra"]["k"][1], len(p))
print(json.dumps(p) == json.dumps(json.loads(text)))
both: list[Person | None] = json.loads(f"[{text}, null, {text}]")
print(len(both), both[1], both[0] == both[2], both[0] == p)


class Folder(TypedDict):
    name: str
    files: dict[str, int]
    folders: "list[Folder]"
    owner: "Owner"


class Owner(TypedDict):
    name: str
    home: "Folder | None"
    friends: "list[Owner]"


def total(folder: Folder) -> int:
    return sum(folder["files"].values()) + sum(total(each) for each in folder["folders"])


u: Owner = {"name": "u", "home": None, "friends": []}
f: Folder = {
    "name": "/",
    "files": {"a": 1},
    "folders": [{"name": "x", "files": {"b": 2, "c": 3}, "folders": [], "owner": u}],
    "owner": u,
}
u["friends"].append({"name": "v", "home": f["folders"][0], "friends": []})
print(total(f), u)
home = u["friends"][0]["home"]
print(home is not None and home["name"], f["owner"]["friends"][0]["name"])
text = json.dumps({"name": "w", "home": None, "friends": [{"name": "z", "home": None, "friends": []}]})
w: Owner = json.loads(text)
print(w["friends"][0], w)
