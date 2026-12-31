"""`object()` as a value that stands for nothing, compared, printed and used as a key."""

import re


class Slot:
    empty = object()

    def __init__(self) -> None:
        self.value: object = Slot.empty

    def show(self) -> str:
        return "empty" if self.value is Slot.empty else repr(self.value)


def hidden(text: str) -> str:
    return re.sub("0x[0-9a-fA-F]+", "0x", text)


s = Slot()
print(s.show())
s.value = [1, 2]
print(s.show())
s.value = object()
print(hidden(s.show()), s.value == s.value, s.value == Slot.empty, s.value != object())
DONE = object()
queue: list[int | object] = [1, 2, DONE, 3]
total = 0
for each in queue:
    if each is DONE:
        break
    if isinstance(each, int):
        total += each
print(total)


def first(values: list[int], default: int | object = DONE) -> int | object:
    for value in values:
        return value
    return default


print(first([5]), first([]) is DONE, first([], 7))
x: object = 5
print(object, type(DONE), Slot, ValueError)
locks = {object(): "a", object(): "b"}
print(len(locks), sorted(locks.values()))
print(bool(object()), not object())
print(type(DONE).__name__, type(DONE) is object, type(3) is object)


MISSING = object()
a = object()
print(a is MISSING, a == MISSING, a != MISSING, a is a, a == a)

d = {a: 1, MISSING: 2}
print(d[a], d[MISSING], len({a, MISSING, a}))
print(type(a).__name__)


def get(values: dict[str, int], key: str, default: object = MISSING) -> int:
    if key in values:
        return values[key]
    if default is MISSING:
        raise KeyError(key)
    return -1


print(get({"a": 1}, "a"), get({"a": 1}, "b", None))
try:
    get({}, "x")
except KeyError as e:
    print("missing", e)
things: list[object] = [1, "a", MISSING, None]
print([x is MISSING for x in things], things.index(MISSING), MISSING in things)
