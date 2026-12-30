"""`vars` and `__dict__` of something that can be anything, and as a function for `json`."""

import json
from dataclasses import dataclass
from types import SimpleNamespace
from typing import Any
class P:
    def __init__(self, x: int) -> None:
        self.x = x
class Q(P):
    def __init__(self, x: int, name: str) -> None:
        super().__init__(x)
        self.name = name
@dataclass
class D:
    a: int
    b: P
class S:
    __slots__ = ("k",)
    def __init__(self) -> None:
        self.k = 1
def f(o: Any) -> Any:
    try:
        return o.__dict__
    except AttributeError as e:
        return str(e)
def g(o: Any) -> Any:
    try:
        return vars(o)
    except TypeError as e:
        return str(e)
print(json.dumps([P(1), Q(2, "q")], default=lambda o: o.__dict__))
print(json.dumps({"d": D(1, P(3))}, default=vars, indent=1))
things: list[Any] = [P(1), Q(2, "q"), S(), 3, "x", None, [1], {"a": 1}, SimpleNamespace(z=1), 2.5, (1, 2)]
for x in things:
    print(f(x), g(x))
