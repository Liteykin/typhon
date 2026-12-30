"""The operators of `operator` that change something, call something, or search."""

import operator
from collections import deque
from functools import reduce
from operator import (
    call,
    countOf,
    delitem,
    iadd,
    iand,
    iconcat,
    ifloordiv,
    ilshift,
    imatmul,
    imod,
    imul,
    indexOf,
    ior,
    ipow,
    irshift,
    is_none,
    is_not_none,
    isub,
    itruediv,
    ixor,
    setitem,
)


class Total:
    def __init__(self, value: int) -> None:
        self.value = value

    def __iadd__(self, other: int) -> "Total":
        self.value += other
        return self

    def __imatmul__(self, other: int) -> "Total":
        self.value *= other + 1
        return self

    def __call__(self, times: int, *, plus: int = 0) -> int:
        return self.value * times + plus

    def scaled(self, by: int) -> int:
        return self.value * by


def show(*values: object, sep: str = "/") -> str:
    return sep.join(str(value) for value in values)


print(iadd(3, 4), isub(3, 4), imul(3, 4), itruediv(3, 4), ifloordiv(-3, 4), imod(-3, 4), ipow(3, 4))
print(iand(6, 3), ior(6, 3), ixor(6, 3), ilshift(1, 70), irshift(-9, 1), iadd(1.5, 2), iadd("a", "b"))
items = [1, 2]
same = iadd(items, [3])
print(items, same is items, iadd(items, (4, 5)), iconcat(items, [6]), imul(items, 2), len(items))
print(iadd((1, 2), (3, 4)))
some = {1, 2, 3}
print(sorted(iand(some, {2, 3, 4})), sorted(some), sorted(ior(some, {9})), sorted(isub(some, {9})), sorted(ixor(some, {3, 5})))
table = {"a": 1}
ior(table, {"b": 2})
print(table)
row = deque([1])
iadd(row, [2])
print(row)
total = Total(3)
print(iadd(total, 4).value, total.value, imatmul(total, 1).value)
start: list[int] = []
print(reduce(iadd, [[1], [2, 3], [4]], start), start, reduce(operator.iadd, [1, 2, 3]))

setitem(items, 0, 10)
setitem(table, "c", 3)
delitem(table, "a")
operator.delitem(items, slice(2, None))
operator.setitem(items, slice(1, 2), [7, 8])
print(items, table, setitem(items, -1, 9), items)

print(countOf([1, 2, 1], 1), countOf("banana", "a"), countOf((x % 3 for x in range(10)), 0))
print(indexOf([1, 2, 1], 2), indexOf("banana", "n"), operator.indexOf((1.0, 2.0), 2))
found = [None, 3, None, 4]
print(is_none(found[0]), is_none(found[1]), is_not_none(found[0]), is_not_none(table.get("b")))
print(list(map(operator.is_none, found)), list(filter(is_not_none, found)))

print(call(len, [1, 2]), call(show, 1, 2, sep="-"), call(show), call(Total, 5).value, call(sorted, [2, 1], reverse=True))
print(call(total, 2, plus=1), call(total.scaled, 3), call(lambda x: x + 1, 1), operator.call(max, 3, 8, 5))
functions = {"up": str.upper, "low": str.lower}
print([call(functions[name], "Ab") for name in functions])
for attempt in (lambda: setitem([1], 1, 2), lambda: delitem({"a": 1}, "b"), lambda: print(indexOf([1], 2))):
    try:
        attempt()
    except (IndexError, KeyError, ValueError) as error:
        print(type(error).__name__, error)
