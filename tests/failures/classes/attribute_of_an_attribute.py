"""What an attribute holds has no such attribute itself."""

import sys
from typing import Any


class Part:
    def __init__(self) -> None:
        self.name = "part"


class Box:
    def __init__(self, value: Any) -> None:
        self.value = value


print(Box(Part()).value.name)
box = Box(len(sys.argv))
print(box.value.name)
