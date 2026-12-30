"""`json` with types that contain themselves, written in the old and the new way."""

import json
from typing import Dict, List, TypeAlias, Union, cast

type Json = None | bool | int | float | str | list[Json] | dict[str, Json]
Old = Union[str, int, List["Old"], Dict[str, "Old"]]
Tree: TypeAlias = "int | tuple[Tree, Tree]"
type Nested = list[Nested]
type Key = int | tuple[Key, ...]
type A = int | list[B]
type B = str | list[A]

TEXT = '{"name": "Ada", "age": 36, "tags": ["x", 1.5, null, true], "more": {"deep": [[[]], {}]}}'
data: Json = json.loads(TEXT)
print(data)
print(json.dumps(data), json.dumps(data, indent=1, sort_keys=True))
again: Json = json.loads(json.dumps(data))
print(again == data)


def get(data: Json, *path: str | int) -> Json:
    for step in path:
        if isinstance(data, dict) and isinstance(step, str):
            data = data.get(step)
        elif isinstance(data, list) and isinstance(step, int):
            data = data[step]
        else:
            return None
    return data


print(get(data, "tags", 1), get(data, "more", "deep", 0), get(data, "nope", 3), get(data, "name", "x"))


def size(tree: Tree) -> int:
    match tree:
        case int():
            return 1
        case (left, right):
            return size(left) + size(right)


print(size(((1, 2), (3, (4, 5)))))
nested: Nested = [[], [[], []]]
nested.append([[]])
print(nested, len(nested[1]))
old: Old = {"a": ["b", 1, {"c": "d"}]}
print(old)
seen: dict[Key, str] = {1: "a", (1, 2): "b", ((1, (2,)), 3): "c"}
print(seen[((1, (2,)), 3)], seen, (1, 3) in seen)
a: A = ["x", [1, ["y"]]] if len(TEXT) < 3 else [[1], "y"]
print(a)


class Settings:
    def __init__(self, values: dict[str, Json]) -> None:
        self.values = values

    def text(self, name: str, default: str = "") -> str:
        found = self.values.get(name)
        return found if isinstance(found, str) else default

    def number(self, name: str) -> float:
        match self.values.get(name):
            case bool():
                raise TypeError(name)
            case int() | float() as x:
                return float(x)
            case other:
                raise TypeError(f"{name} is {other!r}")


settings = Settings(cast(dict[str, Json], data))
print(settings.text("name"), settings.text("age", "?"), settings.number("age"))
try:
    settings.number("tags")
except TypeError as e:
    print(e)


def merge(a: Json, b: Json) -> Json:
    if isinstance(a, dict) and isinstance(b, dict):
        return {k: merge(a.get(k), b[k]) if k in b else a[k] for k in a} | {k: b[k] for k in b if k not in a}
    return a if b is None else b


print(merge(data, {"age": 37, "more": {"x": 1}, "new": [1]}))
