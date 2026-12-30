"""Objects of classes that Python has below `dict`, inside an `Any`."""

from collections import Counter, OrderedDict, defaultdict
from typing import Any


def kind(x: Any) -> str:
    if isinstance(x, dict):
        for key, value in x.items():
            print(key, value)
        print(len(x), list(x), list(x.keys()), list(x.values()), x["a"], "b" in x)
        return "dict"
    if isinstance(x, (list, tuple)):
        return "list"
    return "other"


def is_plain(x: dict[str, int] | OrderedDict[str, int] | Counter[str]) -> bool:
    for item in x.items():
        print(item)
    return isinstance(x, dict)


def in_one_line(x: Any) -> str:
    """The test stands behind what depends on it."""
    print(len(x) if isinstance(x, dict) else -1, [len(each) for each in [x, 5, x] if isinstance(each, dict)])
    return str(dict(x)) if isinstance(x, dict) else "none"


by_name: defaultdict[str, int] = defaultdict(int)
by_name["a"] += 2
print(kind({"a": 1}), kind(OrderedDict(a=1, b=2)), kind(Counter("abb")), kind(by_name))
print(kind([1]), kind(3), kind("a"))
print(is_plain({"a": 1}), is_plain(OrderedDict(a=1)), is_plain(Counter("ab")))
print(isinstance(Counter("a"), dict), isinstance(by_name, (int, dict)), isinstance(by_name, OrderedDict))
print(in_one_line({"a": 1}), in_one_line(Counter("aab")), in_one_line(OrderedDict(b=3)), in_one_line(4))
