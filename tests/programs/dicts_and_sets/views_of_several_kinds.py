"""The keys, values and entries of something that can be one of several kinds of dictionaries."""

from collections import Counter, OrderedDict, defaultdict


def of_classes(numbers: OrderedDict[str, int] | Counter[str] | defaultdict[str, int]) -> None:
    for key, number in numbers.items():
        numbers[key] += number
    numbers.update({"new": 5})
    print(numbers.pop("new"), len(numbers.keys()), sorted(numbers.items()), dict(numbers), 3 in numbers.values())
    print(list(numbers.keys()), numbers.keys() & {"x", "c"}, ("q", 8) in numbers.items(), len(numbers.values()))
    view = numbers.items()
    numbers["later"] = 1
    print(len(view), list(view), list(reversed(view)))
    for key, number in reversed(numbers.items()):
        print(key, number)
    print(list(reversed(numbers.keys())), next(reversed(numbers.values())))


def of_any_kind(numbers: dict[str, int] | OrderedDict[str, int] | Counter[str]) -> None:
    print(len(numbers.items()), list(reversed(numbers.items())), list(reversed(numbers.keys())))
    print(sum(reversed(numbers.values())), dict(numbers))


def of_types(items: dict[str, int] | dict[int, str]) -> None:
    for key, value in reversed(items.items()):
        print(key, value)
    print(list(reversed(items.values())))


def of_counts(counts: Counter[str] | Counter[int]) -> None:
    print(list(reversed(counts.items())), len(counts.keys()))


of_classes(OrderedDict(c=3, d=4))
of_classes(Counter("xxy"))
of_classes(defaultdict(int, q=4))
of_any_kind({"a": 1, "b": 2})
of_any_kind(OrderedDict(c=3, d=4))
of_any_kind(Counter("xxy"))
of_types({"a": 1, "b": 2})
of_types({1: "a", 2: "b"})
of_counts(Counter("aab"))
of_counts(Counter([1, 1, 2]))
