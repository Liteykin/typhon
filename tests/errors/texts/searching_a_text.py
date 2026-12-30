"""`in` and `index` for a text that is a `Collection[str]`."""

from collections.abc import Collection, Sequence


def has(what: str, among: Collection[str]) -> bool:
    return what in among


def either(what: str, among: Collection[str]) -> bool:
    return has(what, among) or has(what.upper(), among)


def place(among: Sequence[str]) -> int:
    return among.index("bc")


def comma(among: Collection[str]) -> bool:
    return "," in among


print(has("bc", ["abc", "bc"]), comma("a,b"), comma(["a", ","]))
print(has("bc", "abc"))
print(either("bc", "abc"))
print(place("abc"))
