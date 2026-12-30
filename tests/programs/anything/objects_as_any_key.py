import json
from dataclasses import dataclass
from datetime import date
from decimal import Decimal
from typing import Any


@dataclass(frozen=True)
class Point:
    x: int

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and other.x == self.x

    def __hash__(self) -> int:
        return hash(self.x)


def pick(values: Any, *keys: Any) -> Any:
    for key in keys:
        values = values[key]
    return values


values: dict[str, Any] = {"point": Point(1), "day": date(2024, 5, 1), "price": Decimal("1.5"), "list": [1, {"a": 2.5}], **json.loads('{"x": {"y": null}}')}
print(pick(values, "point"), pick(values, "day"), pick(values, "price"), pick(values, "list", 1, "a"), pick(values, "x", "y"), pick(values, "point").x)
print([name for name in values if values[name] == Point(1)], values["day"].year, "day" in values)
