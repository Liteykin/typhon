"""`super().__init__(**options)` is fine after the options were all taken out, whatever their order was."""

from typing import Any


class Base:
    def __init__(self, **options: Any) -> None:
        self.color = options.pop("color", "red")
        self.size = options.pop("size", 0)
        super().__init__(**options)


class Named:
    def __init__(self, **options: int) -> None:
        self.found: list[int] = []
        for name in ("a", "b", "c"):
            if name in options:
                self.found.append(options[name])
                del options[name]
        super().__init__(**options)


class Both(Base):
    def __init__(self, name: str, **options: Any) -> None:
        super().__init__(**options)
        self.name = name


for box in (Base(), Base(size=1), Base(color="blue", size=2), Base(size=3, color="green"), Both("x", size=4, color="")):
    print(box.color, box.size)
print(Named(a=1, b=2, c=3).found, Named(c=3, b=2, a=1).found, Named(b=2, a=1).found, Named().found)
for go in range(3):
    try:
        if go == 0:
            Base(color="blue", weight=5, size=2)
        if go == 1:
            Named(a=1, b=2, d=4)
        if go == 2:
            Both("y", size=1, other=2)
    except TypeError as error:
        print(go, error)
