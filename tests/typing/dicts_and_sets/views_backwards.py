"""`reversed` of the keys, values and entries of a dictionary, in a program without types."""

from collections import OrderedDict


def shown(numbers):
    for key, number in reversed(numbers.items()):
        print(key, number)
    return list(reversed(numbers.values()))


def last(ordered):
    return next(reversed(ordered.items())), list(reversed(ordered.keys()))


print(shown({"a": 1, "b": 2}))
print(last(OrderedDict([("x", 1.5), ("y", 2.5)])))
