"""Members of enums, named tuples and dictionaries of `collections`, written as JSON."""

import json
from collections import Counter, OrderedDict, defaultdict
from enum import Enum, IntEnum, StrEnum
from typing import Any, NamedTuple


class Level(IntEnum):
    LOW = 1
    HIGH = 5


class Color(StrEnum):
    RED = "red"


class Size(str, Enum):
    BIG = "big"


class Row(NamedTuple):
    color: Color
    level: Level


def entries(o: Any) -> str:
    return str(dict(o)) if isinstance(o, dict) else "other"


print(json.dumps({"level": Level.HIGH, "low": Level.LOW}))
print(json.dumps([Color.RED, Size.BIG]), json.dumps(Color.RED), json.dumps(Level.LOW))
print(json.dumps(Row(Color.RED, Level.LOW)), json.dumps(Counter("aab")))
print(json.dumps(OrderedDict(b=1, a=2), sort_keys=True))
groups: defaultdict[str, list[int]] = defaultdict(list)
groups["a"].append(1)
print(json.dumps(groups, indent=1))
print(json.dumps({"x": OrderedDict(a=Counter("a")), "y": groups}, separators=(",", ":")))
print(json.JSONEncoder(indent=2).encode([Level.LOW, {"c": Color.RED}]))
print(entries(Counter("aa")), entries(groups), entries({"a": 1}), entries(3))
