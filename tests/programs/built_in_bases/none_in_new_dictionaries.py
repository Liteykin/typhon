"""A new dictionary that only has `None` in it, for a class that takes more."""

from collections import OrderedDict

words = ["b", "a", "b"]
unique = OrderedDict.fromkeys(words)
print(list(unique), unique)
for w in unique:
    print(w)


class Cache(OrderedDict[str, int | None]):
    pass


c = Cache.fromkeys(words)
c["a"] = 3
print(c)


class Box[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items


b = Box([None])
print(b.items)
