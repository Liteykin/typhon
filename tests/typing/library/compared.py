"""Functions for `cmp_to_key`, which compare two items."""

from functools import cmp_to_key


def compare(a, b):
    return (a > b) - (a < b)


def by_length(a, b):
    if len(a) != len(b):
        return len(a) - len(b)
    return -1 if a < b else int(a > b)


def by_price(one, other):
    return compare(one[1], other[1])


print(sorted([3, 1, 2], key=cmp_to_key(compare)))
print(sorted(["bb", "a", "ab"], key=cmp_to_key(by_length)))
names = ["x", "abc"]
names.sort(key=cmp_to_key(by_length), reverse=True)
print(names, max([("tea", 3), ("milk", 1)], key=cmp_to_key(by_price)))
