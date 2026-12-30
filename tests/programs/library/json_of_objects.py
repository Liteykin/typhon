"""`json.dumps` of named tuples, data classes and what has no JSON."""

import json
from dataclasses import dataclass
from typing import Any, NamedTuple


class Spot(NamedTuple):
    x: int
    y: float


@dataclass
class User:
    name: str
    age: int


class Plain:
    pass


def write(x: Any) -> None:
    try:
        print(json.dumps(x))
    except TypeError as e:
        print("TypeError:", e)


write(Spot(1, 2.5))
write(User("Ada", 36))
write([1, "a", None, True, 2.5, [Spot(3, 4.0)], {"a": (1, 2)}])
write({"a": Plain()})
write({1, 2})
write(b"abc")
write(bytearray(b"abc"))
write(frozenset({1}))
write({(1, 2): 3})
write({1: 2, None: 3, 2.5: 4, True: 5})


def load_user(text: str) -> User:
    data = json.loads(text)
    return User(data["name"], data["age"])


print(load_user('{"name": "Bob", "age": 5}'))


def count(tree: Any) -> int:
    if isinstance(tree, dict):
        return 1 + sum(count(x) for x in tree.values())
    if isinstance(tree, list):
        return 1 + sum(count(x) for x in tree)
    return 1


print(count(json.loads('{"a": [1, 2, {"b": null}], "c": "d"}')))
settings: dict[str, Any] = json.loads('{"deep": {"list": [1, [2, [3]]]}, "on": true}')
print(settings["deep"]["list"][1][1][0], settings["on"])
settings["new"] = {"k": [1]}
settings["deep"]["list"].append("more")
print(json.dumps(settings, sort_keys=True))
thing: object = json.loads("[1, 2]")
print(thing, isinstance(thing, list))
if isinstance(thing, list):
    print(len(thing))
try:
    json.loads("{")
except json.JSONDecodeError as e:
    print(e)
print(json.loads("3") + 1, json.loads('"x"') * 2, json.loads("null"))
