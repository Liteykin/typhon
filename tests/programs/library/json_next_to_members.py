"""`json.loads` into an `Any` that can also be a member of an enum or an object of a small class."""

import json
from dataclasses import dataclass
from enum import Enum
from typing import Any


class Colour(Enum):
    RED = 1
    BLUE = "b"


@dataclass(frozen=True)
class Point:
    x: int = 1


things: list[Any] = [Colour.RED, Point(), json.loads("5")]
things.append(json.loads('{"a": [1, 2.5, true, null, "b", {"c": []}], "b": 7}'))
print(things, things[2] + 1, things[3]["a"][0] + things[3]["b"])
