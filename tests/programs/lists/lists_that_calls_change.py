"""A call changes a list that a loop has just filled, and then a number needs more than 64 bits. Every function calls
itself, so that it stays one of its own."""


def take(numbers: list[int], by: int, deep: int) -> int:
    if deep:
        return take(numbers, by, deep - 1) + 1
    numbers.pop()
    return by * by


def empty(numbers: list[float], by: int, deep: int) -> int:
    if deep:
        return empty(numbers, by, deep - 1) + 1
    numbers.clear()
    return by * by


def add(numbers: list[bool], by: int, deep: int) -> int:
    if deep:
        return add(numbers, by, deep - 1) + 1
    numbers.append(by > 5)
    numbers.append(by < 5)
    return by * by


def keep(numbers: list[int], by: int, deep: int) -> None:
    if deep:
        keep(numbers, by, deep - 1)
        return
    numbers.append(by * by)
    numbers.append(1)


def ways(path: list[int], left: int, by: int) -> int:
    if left == 0:
        found = sum(path) * by
        path.clear()
        return found
    path.append(left)
    found = ways(path, left - 1, by) * by
    path.append(left)
    return found + len(path)


def one_less(by: int) -> None:
    if by > 3:
        one_less(3)
    numbers: list[int] = []
    for i in range(3):
        numbers.append(i)
    print(take(numbers, by, 9), numbers)


def nothing_left(by: int) -> None:
    if by > 3:
        nothing_left(3)
    halves: list[float] = []
    for i in range(5):
        halves.append(i / 2)
    print(empty(halves, by, 9), halves)
    halves.append(1.5)
    print(halves)


def two_more(by: int) -> None:
    if by > 3:
        two_more(3)
    flags: list[bool] = []
    for i in range(4):
        flags.append(i % 2 == 0)
    print(add(flags, by, 9), flags)


def two_more_without_a_result(by: int) -> None:
    if by > 3:
        two_more_without_a_result(3)
    kept: list[int] = []
    for i in range(3):
        kept.append(i * i)
    keep(kept, by, 9)
    print(kept, len(kept))


def back_and_forth(by: int) -> None:
    if by > 3:
        back_and_forth(3)
    path: list[int] = []
    for i in range(3):
        path.append(i)
    print(ways(path, 6, by), path)


one_less(10**10)
nothing_left(10**10)
two_more(10**10)
two_more_without_a_result(10**10)
back_and_forth(10**10)
