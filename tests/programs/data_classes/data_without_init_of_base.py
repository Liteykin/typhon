"""A data class below a plain one doesn't call the `__init__` of its base."""

import sys
from dataclasses import dataclass


class Plain:
    def __init__(self, size: int) -> None:
        self.size = size


@dataclass
class Box(Plain):
    pass


box = Box()
print(box, hasattr(box, "size"))
try:
    print(box.size)
except AttributeError as error:
    print(error)
box.size = len(sys.argv)
print(box, box.size)
plain: Plain = Box() if len(sys.argv) > 4 else Plain(3)
print(plain.size)
