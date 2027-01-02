"""Slicing takes only initialized entries and shares no buffer with the growing source."""


def pieces(length: int) -> int:
    items: list[int] = []
    for i in range(length):
        items.append(i)
    total = 0
    for start in [-200, -2, 0, 1, length, 300]:
        for stop in [-3, 0, 1, length, 200]:
            copied = items[start:stop]
            copied.append(7)
            total += sum(copied)
    if items:
        items[0] = 2**72
    return total + sum(items[:3])


def grow(length: int) -> None:
    numbers = [17, 18, 19]
    for i in range(length):
        numbers.append(i)
        if i % 19 == 17:
            numbers.clear()
        if i % 3 == 1:
            numbers.append(-i)
    selected = [x * 2 for x in numbers if x % 2]
    print(len(numbers), sum(numbers), len(selected), sum(selected))


def counted(stop: int) -> None:
    items: list[int] = []
    for i in range(3, 516):
        items.append(i ^ stop)
    print(len(items), items[0], items[-1], sum(items))
    partial: list[int] = []
    for i in range(513):
        if i >= stop:
            break
        if i % 2:
            partial.append(i)
    partial.append(2**80)
    print(len(partial), sum(partial))


for stop in [0, 7, 128, 513]:
    counted(stop)


for n in [0, 1, 2, 3, 4, 7, 8, 15, 16, 63, 64, 127, 128, 129, 250]:
    grow(n)
    flags = [i % 3 == 0 for i in range(n)]
    pairs = [(i, i + 1) for i in range(n)]
    print(n, pieces(n), sum(flags[1:-1]), sum(x + y for x, y in pairs[2:]))
