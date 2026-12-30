"""`fields` of something that isn't there, and options that aren't written down."""

from dataclasses import (
    dataclass,
    field,
    fields,
)


@dataclass
class Point:
    x: int = 1
    y: int = field(default=2, metadata={"unit": "m"})


for each in fields(Point):
    print(each.name, each.default, each.metadata["unit"])
print(fields(5))
