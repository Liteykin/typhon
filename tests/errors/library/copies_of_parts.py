"""`copy` of a part of an object, and of objects that need more than their items."""

from collections import OrderedDict, UserList, deque


class Items(UserList[int]):
    def again(self) -> object:
        return super().copy()


class Lines(deque[int]):
    def __init__(self, name: str) -> None:
        super().__init__(maxlen=5)
        self.name = name


def again(items: OrderedDict[str, int]) -> object:
    return super().copy()


print(Items([1]).again(), Lines("a").copy())
