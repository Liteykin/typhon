"""Objects that get attributes which their class does not mention."""

import sys
from typing import Any


class Config:
    def __init__(self, **values: int | str) -> None:
        self.count = len(values)
        for name, value in values.items():
            setattr(self, name, value)

    def show(self) -> str:
        return f"{self.count}"


c = Config(width=5, title="hello", count=7)
print(c.width, c.title, c.count, c.show())
for name in ["width", "title", "count", "other"]:
    print(name, hasattr(c, name), getattr(c, name, None))
c.color = "red"
print(c.color, hasattr(c, "color"), hasattr(c, "colour"))
del c.color
try:
    print(c.color)
except AttributeError as error:
    print(error)
try:
    del c.color
except AttributeError as error:
    print(error)
delattr(c, "width")
print(hasattr(c, "width"))
wide: int = c.count + 1
print(wide)
print(c.title.upper())


class Below(Config):
    def __init__(self) -> None:
        super().__init__(a=1)
        self.b = 2


b = Below()
setattr(b, sys.argv[0][:0] + "zz", 2**70)
print(b.a, b.b, b.zz, b.count)
