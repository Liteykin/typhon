"""`map`, `filter` and `key=` make their function once, before they look at any item."""


def told(x: int) -> int:
    print("told", x)
    return x


def items() -> list[int]:
    print("items")
    return [3, 1, 2]


print(list(map(lambda a, b=told(1): a + b, items())))
print(list(filter(lambda a, b=told(2): a > b, items())))
print(list(map(lambda a, b=told(3): a + b, items()[:0])))
print(sorted(items(), key=lambda a, b=told(4): -a * b))
print(sorted(items(), key=lambda a, b=told(4): -a * b, reverse=told(0) > 0))
print(sorted(items(), reverse=told(1) > 0, key=lambda a, b=told(4): -a * b))
print(max(items(), key=lambda a, b=told(5): -a * b))
first, *rest = map(lambda a, b=told(6): a + b, items())
print(first, rest)
for x in map(lambda a, b=told(7): a + b, [1, 2]):
    print(x)

k = 1
for x in map(lambda a, k=k: a + k, items()):
    k += 1
    print(x)
for x in map(lambda a: a + k, items()):
    k += 1
    print(x)


class Typhon:
    def __init__(self, by: int) -> None:
        self.by = by
        self.next: Typhon | None = None

    def add(self, x: int) -> int:
        return self.by + x


a, b = Typhon(1), Typhon(10)
b.next = Typhon(100)
for x in map(a.add, [1, 2, 3]):
    a = b
    print(x)
for x in map(b.next.add, [1, 2, 3]):
    b.next = a
    print(x)
print(sorted([3, 1], key=a.add), max([3, 1], key=b.next.add), list(filter(a.add, [1, -10])))
for q in [1, 2]:

    def times(x: int) -> int:
        return x * q

    print(list(map(times, [1, 2])))
