"""`json.JSONEncoder`, and what `cls=`, `default=` and `skipkeys=` of `json.dumps` do."""

import io
import json
import sys
from collections import OrderedDict
from dataclasses import asdict, dataclass, is_dataclass
from datetime import date, datetime
from decimal import Decimal
from enum import Enum
from pathlib import Path
from typing import Any, NamedTuple


class Color(Enum):
    RED = "red"


@dataclass
class Point:
    x: int
    y: float


@dataclass(frozen=True)
class Spot:
    x: int


class Pair(NamedTuple):
    a: Any
    b: int


class Encoder(json.JSONEncoder):
    """Writes what the others can't."""

    def default(self, o: Any) -> Any:
        if isinstance(o, Point):
            return {"x": o.x, "y": o.y}
        if isinstance(o, (set, frozenset)):
            return sorted(o)
        if isinstance(o, Color):
            return o.value
        if isinstance(o, (date, datetime)):
            return o.isoformat()
        if isinstance(o, bytes):
            return o.hex()
        return super().default(o)


def as_text(o: Any) -> str:
    print("asked for", type(o).__name__)
    return str(o)


mixed = [Point(1, 2.5), {"c": Color.RED, "d": {3, 1, 2}}, (date(2020, 1, 2), b"ab"), Pair(Point(3, 4.0), 5), None, True]
print(json.dumps(mixed, cls=Encoder))
print(json.dumps(mixed, cls=Encoder, indent=2))
print(json.dumps({"p": Path("a/b"), "d": Decimal("1.10")}, default=as_text))
print(json.dumps({"b": 1, "a": Point(1, 2.0)}, cls=Encoder, sort_keys=True, separators=(",", ":")))
print(json.dumps({"é": "ü\n", 1: 2, None: 3, True: 4, 2.5: 5}, cls=Encoder, ensure_ascii=False))
keys: dict[int | str | bytes | tuple[int, int], int] = {(1, 2): 1, "a": 2, b"x": 3, 4: 5}
print(json.dumps(keys, skipkeys=True), json.dumps(keys, skipkeys=True, indent=1))
only: dict[int | str | bytes | tuple[int, int], int] = {(1, 2): 1}
print(json.dumps(only, skipkeys=True), json.dumps(only, skipkeys=True, indent=1))
print(json.dumps(Point(1, 2.0), cls=Encoder), json.dumps({1, 5, 2}, default=sorted))
print(json.dumps([Spot(1), Spot(2)], default=lambda o: {"spot": o.x}))
print(json.dumps("text", cls=Encoder), json.dumps(None, cls=Encoder), json.dumps([], cls=Encoder, indent=3))

for problem in range(6):
    x: list[Any] = [1]
    try:
        if problem == 0:
            x.append(x)
            json.dumps(x, cls=Encoder)
        elif problem == 1:
            json.dumps([Spot(1)], cls=Encoder)
        elif problem == 2:
            json.dumps([Spot(1)], default=lambda o: o)
        elif problem == 3:
            json.dumps([Point(1, 1.0)], default=lambda o: [o])
        elif problem == 4:
            json.dumps([1.5, float("nan")], cls=Encoder, allow_nan=False)
        else:
            json.dumps([{(1, 2): 3}], cls=Encoder)
    except (TypeError, ValueError) as e:
        print(problem, type(e).__name__, e)

encoder = Encoder(indent=1, sort_keys=True)
print(encoder.indent, encoder.sort_keys, encoder.skipkeys, encoder.item_separator + "|" + encoder.key_separator)
print(list(encoder.iterencode({"b": [1, Point(1, 2.0), []], "a": {}})))
for value in ([], {}, "a", 1, [[1]], [[], [2]], {"a": {"b": []}}, [Point(1, 2.0)], {"p": Point(1, 2.0)}):
    print(list(Encoder().iterencode(value)), list(Encoder(separators=("", "")).iterencode(value)))
print(json.JSONEncoder().encode({"a": [1, 2.5, "x"]}), json.JSONEncoder(default=str).encode([date(2020, 1, 1)]))

out = io.StringIO()
json.dump(mixed, out, cls=Encoder)
print(out.getvalue() == json.dumps(mixed, cls=Encoder))
out = io.StringIO()
try:
    json.dump([1, {"a": 2, "b": 3j}], out, default=lambda o: Encoder().default(o))
except TypeError as e:
    print(e, out.getvalue())
out = io.StringIO()
wrong: list[Any] = [1, {"a": 2, "b": 3j}]
try:
    json.dump(wrong, out)
except TypeError as e:
    print(e, out.getvalue())
