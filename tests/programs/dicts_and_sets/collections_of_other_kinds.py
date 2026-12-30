"""`==` between collections with other types in them, behind `Any` and `object`."""

from collections import Counter, OrderedDict, defaultdict, deque
from typing import Any


def same(a: object, b: object) -> bool:
    return a == b


whole: Any = deque([1, 2])
parts: Any = deque([1.0, 2.0])
print(whole == parts, whole != parts, whole == deque([1, 3]))

values: list[Any] = [deque([1, 2]), "a", deque(["a"])]
print(deque([1.0, 2.0]) in values, deque(["a"]) in values)

ages: Any = OrderedDict(a=1, b=2)
print(ages == OrderedDict(a=1.0, b=2.0), ages == OrderedDict(b=2, a=1))

print(same(deque([1, 2]), deque([1.0, 2.0])), same(Counter("ab"), Counter("ba")), same(Counter("ab"), {"a": 1, "b": 1}))
print(same(Counter([1, 1]), Counter([1.0, 1.0])), same(Counter(a=0, b=1), Counter(b=1)), same(Counter(a=1), Counter(b=1)))
print(same(defaultdict(int, {1: 2}), defaultdict(float, {1: 2.0})), same([1, 2], [1.0, 2.0]), same({1: 2}, {1.0: 2.0}))
