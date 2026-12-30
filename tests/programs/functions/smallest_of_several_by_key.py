"""`min` and `max` of several values with a `key`, and of one list."""


class Box:
    def __init__(self, name: str, size: int) -> None:
        self.name = name
        self.size = size


a, b, c = Box("a", 5), Box("b", 2), Box("c", 5)
print(min(a, b, c, key=lambda box: box.size).name, max(a, b, c, key=lambda box: box.size).name)
print(min("bb", "a", key=len), max("bb", "a", "cc", key=len), min([3, -4], key=abs), max([], default=5, key=abs))
print(max(1.5, 2.5, key=lambda x: -x), min((1, "b"), (1, "a"), key=lambda pair: pair[1]))
