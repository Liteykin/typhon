"""Numbers beyond 64 bits in unions, `Any`, JSON and copies."""

import copy
import json
import sys
from collections.abc import Callable, Iterator
from dataclasses import dataclass, field, replace
from pprint import pprint
from typing import Any, NamedTuple, TypedDict

one = len(sys.argv)
big = 2**64 * one
odd = -(2**63) * one + 5


class Row(NamedTuple):
    name: str
    size: int
    of: tuple[int, int]


class Entry(TypedDict):
    id: int
    ids: list[int]


rows = [Row("a", big, (odd, 1)), Row("b", odd, (big, big + 1))]
print(rows, rows[0].size, rows[1].of[1], rows[0]._replace(size=3), sorted(rows, key=lambda row: row.size))
entry: Entry = {"id": big, "ids": [odd, big]}
print(entry, entry["id"] + 1, json.dumps(entry), entry["ids"][0])
entry["id"] *= big
print(entry["id"], entry)


@dataclass
class Box[T]:
    value: T
    others: list[T] = field(default_factory=list)

    def get(self) -> T:
        return self.value


print(Box(big), Box(odd, [big]).others, Box(big).get() - 1, replace(Box(big), value=7), Box((big, 1)).get())
either: list[int | float | str] = [big, float(big), "x", odd, 1.5]
print(either, either.index(float(big)), big + 1 in either, big in either, either[0] == either[1])
for thing in either:
    match thing:
        case int():
            print("int", thing * 2)
        case float():
            print("float", thing)
        case _:
            print("other", thing)
anything: list[Any] = [big, [odd, big], {"a": big}, (big, None), None, 3]
print(anything, repr(anything[0]), str(anything[1]), anything[2] == {"a": big}, anything == copy.deepcopy(anything))
x: Any = big
print(x, x == big, x + 1, isinstance(x, int), x * 1.0, [x], hash(x), {x: x}, f"{x:,}", f"{x:>30}|")

text = json.dumps({"n": [big, odd, 1], "x": {"y": -big}})
print(text)
loaded = json.loads(text)
print(loaded, loaded["n"][0] + 1, loaded["x"]["y"], loaded == {"n": [big, odd, 1], "x": {"y": -big}})
print(json.loads("[12345678901234567890123, -9223372036854775807, -9223372036854775808, 9223372036854775808, 5]"))
again: dict[str, list[int]] = json.loads('{"a": [1, 99999999999999999999], "b": [], "c": [-99999999999999999999]}')
print(again, again["a"][1] + 1, sum(sum(v) for v in again.values()))
whole: int = json.loads("123456789012345678901234567890")
print(whole)


def load(text: str) -> list[int]:
    return json.loads(text)


for text in ["[1, 2]", "[1, 100000000000000000000]", "[1, x]", "[-9223372036854775700]"]:
    try:
        print(load(text), load(text)[-1] % 1000)
    except json.JSONDecodeError as error:
        print(error)
pprint({"key" * 5: [big * i for i in range(6)], "b": (odd, big), "c": {big: 1, 2: big}})
nested: dict[int, dict[int, list[int]]] = {big: {odd: [big]}}
nested[big][odd].append(big**2)
nested.setdefault(7, {})[big + 1] = [1]
clone = copy.deepcopy(nested)
clone[big][odd][0] = 0
shallow = copy.copy(nested)
shallow[1] = {}
print(nested, clone, shallow, nested == clone, nested[big] == shallow[big], len(nested))
print(nested | {5: {big: [big]}}, list({**nested, 1: {2: [3]}}.keys()), list(nested.values()))
maybe: int | None = big if one else None
print(maybe, [maybe], (maybe, None), maybe is None, maybe == big)
holder: dict[str, int | None] = {"a": big, "b": None}
print(holder, holder["a"], holder.get("b"), holder.get("c", odd), holder == {"b": None, "a": big})
functions: list[Callable[[], int]] = [lambda: big, lambda: odd * 2, lambda n=big: n + 1]
print([f() for f in functions])


def spread(*args: int, **kwargs: int) -> tuple[int, ...]:
    return (*args, *kwargs.values())


print(spread(big, 1, a=odd, b=big + 1), spread(*[big, 2], **{"z": big}))


def chain(count: int) -> Iterator[tuple[int, int]]:
    total, last = 1, 0
    while count:
        yield total, last
        total, last = total * 10**7, total
        count -= 1


for total, last in chain(5):
    print(total, last, end=" ")
print(list(chain(4)), dict(chain(6)), max(chain(5)), next(chain(1)))
flags: dict[tuple[int, int], int] = {}
for i in range(30):
    flags[i**20, -i] = i
    flags[-(2**63) + i, i] = -i
print(sum(flags.values()), flags[29**20, -29], (29**20, 5) in flags, flags[-(2**63) + 7, 7], len(flags))
for i in range(0, 30, 2):
    del flags[i**20, -i]
print(len(flags), list(flags)[:3], flags.pop((-(2**63), 0)), flags.popitem())
work = [i**17 for i in range(1, 60)]
while len(work) > 3:
    work = [a + b for a, b in zip(work[::2], work[1::2])]
print(work)
for i in range(200):
    work[i % 3] += work[(i + 1) % 3] * (i % 5)
    work[i % 3] %= 10**40
print(work)
work.sort()
print(work, sorted(work, key=abs, reverse=True), sorted((x % 7, x) for x in work), min(work, key=lambda x: x % 10))
print([x == y for x, y in zip([big, 5], [float(big), 5.0])], big == float(big))
print(
    list(enumerate([big])),
    list(zip([big], [odd])),
    list(map(lambda x: x + 1, [big, odd])),
    list(filter(None, [big, 0])),
)
print(
    tuple([big, 1]),
    set((big, big)),
    frozenset([big]),
    list({big: 1}),
    list(reversed([big, odd])),
    [big, odd] < [big, 0],
)
print(" ".join(map(str, [big, odd])), "%d %s" % (big, [big]), "{} {!r}".format(big, [odd]), f"{[big]}", str((big,)))
