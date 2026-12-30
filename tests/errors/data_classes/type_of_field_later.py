"""The type of a field is only there as a text."""
from dataclasses import dataclass, fields


@dataclass
class Point:
    name: "str"
    x: int = 0


for field in fields(Point):
    print(field.name, field.type)
print([field.type for field in fields(Point("a"))])
