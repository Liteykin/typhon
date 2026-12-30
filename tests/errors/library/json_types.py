"""What `json` can't write, and types that it can't read into."""

import json
from collections import Counter
from dataclasses import dataclass
from enum import Enum


@dataclass
class Point:
    x: int


class Color(Enum):
    RED = 1


json.dumps({1, 2})
json.dumps([Point(1)])
json.dumps({(1, 2): 3})
json.dumps(Counter("abc"))
json.dumps({"color": Color.RED})
data = json.loads("[1]")
print(json.loads("[1]")[0])
pair: tuple[int, int] = json.loads("[1, 2]")
numbers: dict[int, str] = json.loads("{}")
point: Point = json.loads("{}")
either: list[int] | list[str] = json.loads("[]")
json.dumps([1], indents=2)
