from dataclasses import dataclass
from typing import ClassVar


@dataclass
class Point:
    x: int
    made: ClassVar[int] = 0


print(len(Point.__dataclass_fields__))
