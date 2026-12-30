"""`json.loads` with dictionaries that a program makes itself, which are `dict`s too."""

import json
from collections import OrderedDict
from typing import Any


def size(x: Any) -> int:
    if isinstance(x, dict):
        return 1 + sum(size(value) for value in x.values())
    if isinstance(x, list):
        return 1 + sum(size(value) for value in x)
    return 1


def renamed(pairs: list[tuple[str, Any]]) -> Any:
    return OrderedDict((key.upper(), value) for key, value in pairs)


text = '{"b": 1, "a": [{"d": 1, "c": 2}, {}], "z": null}'
data = json.loads(text, object_pairs_hook=OrderedDict)
print(data, isinstance(data, dict), isinstance(data["a"][0], dict), isinstance(data["a"], dict))
print(size(data), list(data["a"][0]))
data.move_to_end("b")
print(data)
print(json.loads(text, object_pairs_hook=renamed))
