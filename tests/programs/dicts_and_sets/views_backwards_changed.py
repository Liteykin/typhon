"""Dictionaries that change while `reversed` goes over them, or before it gives the first item."""

from collections import OrderedDict

numbers = {"a": 1, "b": 2, "c": 3}
try:
    for key, number in reversed(numbers.items()):
        print(key)
        numbers[key * 2] = number
except RuntimeError as error:
    print(error, numbers)
try:
    for number in reversed(numbers.values()):
        print(number, numbers.popitem())
except RuntimeError as error:
    print(error, numbers)

for change in range(3):
    keys, values, entries = reversed(numbers.keys()), reversed(numbers.values()), reversed(numbers.items())
    if change == 1:
        numbers["new"] = 4
    elif change == 2:
        numbers["a"] = 9
    for kind in range(3):
        try:
            if kind == 0:
                print(next(keys), list(keys))
            elif kind == 1:
                print(next(values), list(values))
            else:
                print(next(entries), list(entries))
        except RuntimeError as error:
            print(change, kind, error)

ordered = OrderedDict([("a", [1]), ("b", [2]), ("c", [3])])
for change in range(3):
    ordered_keys, lists, pairs = reversed(ordered.keys()), reversed(ordered.values()), reversed(ordered.items())
    if change == 1:
        ordered["d"] = [4]
    elif change == 2:
        ordered.move_to_end("a")
    for kind in range(3):
        try:
            if kind == 0:
                print(next(ordered_keys), list(ordered_keys))
            elif kind == 1:
                print(next(lists), list(lists))
            else:
                print(next(pairs), list(pairs))
        except RuntimeError as error:
            print(change, kind, error)
