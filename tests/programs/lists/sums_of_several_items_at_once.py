"""Sums of lists with tests and choices for each item, in the forms that work on several items at once."""


def limited(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert -5 < x and x < 1000
        total += x
    return total


def turned(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert 1000 > x and x > -5
        total -= x
    return total


def mixed(xs: list[int], mask: int) -> int:
    total = 0
    for x in xs:
        total += (x & mask) - (x | 3) + (x ^ mask)
    return total


def chosen(xs: list[int]) -> int:
    total = 0
    for x in xs:
        total += x if x != 3 else 0
    return total


def smaller(xs: list[int]) -> int:
    total = 0
    for x in xs:
        if x < 4:
            total += x
    return total


def counted(xs: list[int], limit: int) -> int:
    total = 0
    for x in xs:
        total += x < limit
    return total


def unlike(xs: list[int]) -> int:
    total = 0
    for x in xs:
        total += not x == 4
    return total


def pairs(xs: list[int], ys: list[int]) -> int:
    total = 0
    for i in range(min(len(xs), len(ys))):
        total += xs[i] - ys[i]
    return total


def both(xs: list[int]) -> tuple[int, int]:
    total = 0
    n = 0
    for x in xs:
        total += x + 1 - 2
        n += 1
    return total, n


def last(xs: list[int]) -> tuple[int, int]:
    total = 0
    i = 0
    while i < len(xs):
        total += xs[i]
        i += 1
    return total, i


def bounded(xs: list[int]) -> int:
    total = 0
    for x in xs:
        assert 0 <= x <= 1000
        total += x
    return total


for size in (0, 1, 15, 16, 17, 100):
    items = [n * 7 % 23 for n in range(size)]
    print(size, limited(items), turned(items), mixed(items, 12), chosen(items), smaller(items), counted(items, 9))
    print(unlike(items), pairs(items, items[1:]), both(items), last(items), bounded(items))
for wrong in (-5, 1000, 2**62):
    items = [1] * 40
    items[33] = wrong
    for check in (limited, turned, bounded):
        try:
            print(check(items))
        except AssertionError:
            print("no", wrong)
print(last([2**62, 2**62 - 1] + [0] * 30), last([2**62, 2**62, -(2**62)] + [1] * 30))
