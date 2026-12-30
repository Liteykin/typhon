"""The only values in an `Any` are dictionaries, so nothing else has code for its operators."""

from typing import Any


def get(x: Any, key: str) -> Any:
    return x[key]


def put(x: Any) -> None:
    x["b"] = {"c": 1}
    x["b"]["c"] = {"d": 2}
    del x["a"]


d: Any = {"a": {"b": 1}}
print(get(d, "a"))
put(d)
print(d, d["b"]["c"])
