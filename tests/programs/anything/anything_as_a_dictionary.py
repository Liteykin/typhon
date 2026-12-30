"""`dict(x)`, `{**x}` and `|` with an `Any`, which only works if there is a dictionary in it."""

from typing import Any
import json


class A:
    def __init__(self) -> None:
        self.x = 1


def show(x: Any) -> None:
    try:
        y = dict(x)
        y["new"] = 1
        print(y, x)
    except TypeError as e:
        print("TypeError", e)
    try:
        print({**x, "z": 2}, {"a": 0, **x})
        z: dict[str, Any] = {**x}
        z["more"] = [1]
        print(z, x)
    except TypeError as e:
        print("TypeError", e)


for text in ['{"a": 1, "b": [1, null]}', "{}", "4", "null", "true", "1.5"]:
    show(json.loads(text))
show({"k": 1})
d = {"i": 5}
show(d)
print(d)


def over(a: Any, b: dict[str, int]) -> dict[str, Any]:
    return {**b, **a, "last": 1}


print(over({"i": 1.5}, d))
