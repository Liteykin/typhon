"""Branches choose how many items a local list gets, also when a calculation needs large integers."""


def collect(flags: int, n: int) -> int:
    items: list[int] = []
    if flags & 1:
        items.append(3)
    if flags & 2:
        items.append(5)
    extra = n * n
    total = len(items)
    for item in items:
        total += item
    return total + extra


def repeat(n: int) -> int:
    total = 0
    for i in range(n):
        items = [i]
        if i % 2 == 0:
            items.append(-1)
        else:
            items.append(4)
        total += len(items) + items[-1]
    return total


def many(n: int) -> int:
    items: list[int] = []
    for i in range(n):
        items.append(i)
    return len(items) + items[-1]


for flags in range(4):
    print(collect(flags, 7), collect(flags, 2**40))
print(repeat(31), many(1000))
