"""`copy` of a class whose `__init__` takes nothing."""

from collections import OrderedDict


class Cache(OrderedDict[str, int]):
    def __init__(self) -> None:
        super().__init__()
        self.hits = 0

    def copy(self) -> "Cache":
        new = super().copy()
        print(type(new).__name__)
        return new


c = Cache()
c["a"] = 1
print(c.copy())
