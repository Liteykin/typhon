"""`copy` of objects below the classes of `collections`, which goes to their `__init__`."""

from collections import OrderedDict, defaultdict, deque


class Two(OrderedDict[str, int]):
    def __init__(self, a: int) -> None:
        super().__init__()
        self.a = a


class Fixed(deque[int]):
    def __init__(self, items: list[int]) -> None:
        super().__init__(items, 3)


class Own(defaultdict[str, int]):
    def __init__(self) -> None:
        super().__init__(int)


print(Two(1).copy())
print(Fixed([1]).copy())
print(Own().copy())
