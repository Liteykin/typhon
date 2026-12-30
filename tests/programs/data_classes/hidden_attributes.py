"""`field(repr=False)` hides an attribute from `print` and `pprint`."""

import pprint
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Shape:
    name: str
    hidden: int = field(default=0, repr=False)


@dataclass
class Other:
    name: str
    hidden: int = field(default=0, repr=False)
    more: int = 3


print(Shape("a"), [Shape("b")], Other("c"), [Other("d")])
pprint.pprint(Shape("a"))
pprint.pprint([Other("a")])
