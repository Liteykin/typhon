"""`isinstance` stands behind what depends on it, for all classes that Python has below `dict`."""

from collections import Counter, OrderedDict, defaultdict
from typing import Any


def kind(x: Any) -> str:
    print(len(x) if isinstance(x, dict) else -1, [len(each) for each in [x, 5, x] if isinstance(each, dict)])
    if isinstance(x, dict):
        return "dict " + str(len(x))
    return "other"


groups: defaultdict[str, int] = defaultdict(int)
groups["a"] += 1
for thing in [{"a": 1}, Counter("abca"), OrderedDict([("x", 1), ("y", 2)]), groups, 5, "ab"]:
    print(kind(thing))
