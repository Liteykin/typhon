"""Lists and dictionaries that are an `Any` and know more about their items than that."""

from typing import Any


def change_list(x: Any, item: Any) -> None:
    x.append(item)
    x.extend([item, item])
    x.insert(0, item)
    x.insert(-1, x[0])
    x.insert(100, item)
    print(x, x.pop(), x.pop(0), x.pop(-2), x)
    x.reverse()
    print(x, x.copy(), x.count(item), x.index(item))
    x.remove(item)
    x += [item]
    print(x)
    for bad in (100, -100):
        try:
            x.pop(bad)
        except IndexError as e:
            print(e)
    x.clear()
    for change in (lambda: x.pop(), lambda: x.remove(item)):
        try:
            change()
        except (IndexError, ValueError) as e:
            print(type(e).__name__, e)
    print(x)


def change_dict(x: Any, more: Any, key: Any, value: Any) -> None:
    x.update(more)
    print(x, x.setdefault(key, None), x.popitem(), x)
    print(x.setdefault(key, value), x.pop(key), x.pop(key, "gone"), x)
    x |= more
    print(x.copy() if isinstance(key, str) else x)
    x.clear()
    print(x, x.get(key), x.get(key, 1))
    for change in (lambda: x.popitem(), lambda: x.pop(key), lambda: x.append(1)):
        try:
            change()
        except (KeyError, AttributeError) as e:
            print(type(e).__name__, e)


numbers = [1, 2]
words = ["a", "b"]
mixed: list[int | str | None] = [1, "x", None]
anything: list[Any] = [1.5, "x"]
change_list(numbers, 7)
change_list(words, "z")
change_list(mixed, None)
change_list(anything, (1, 2))
print(numbers, words, mixed, anything)
ages = {"ada": 36}
names = {1: "one", 2: "two"}
many: dict[str, int | str] = {"a": 1, "b": "c"}
change_dict(ages, {"bob": 3}, "bob", 3)
change_dict(names, {5: "five"}, 5, "five")
change_dict(many, {"k": "v"}, "k", "v")
print(ages, names, many)


# What is known to be one of several kinds of lists or dictionaries.
def first(x: list[int] | list[int | str] | dict[int, int]) -> None:
    x[0] = 5
    del x[1]


row: list[int | str] = ["a", "b"]
table = {0: 1, 1: 2}
first(numbers := [1, 2, 3])
first(row)
first(table)
print(numbers, row, table)
