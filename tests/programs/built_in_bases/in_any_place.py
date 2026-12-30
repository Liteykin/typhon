"""Objects of classes below built-in types where any object can be."""
import sys
from typing import Any


class Stack(list[int]):
    pass


class Table(dict[str, int]):
    def total(self) -> int:
        return sum(self.values())


class Words(set[str]):
    pass


class Name(str):
    def shout(self) -> str:
        return self.upper() + "!"


class Meters(float):
    def __repr__(self) -> str:
        return f"{float(self)} m"


class Count(int):
    pass


def look(x: Any) -> str:
    kinds = [isinstance(x, list), isinstance(x, dict), isinstance(x, set), isinstance(x, str), isinstance(x, int), isinstance(x, float)]
    return f"{x} {x!r} {type(x).__name__} {''.join('01'[k] for k in kinds)}"


def see(x: object) -> str:
    if isinstance(x, list):
        return "list " + str(x)
    if isinstance(x, dict):
        return "dict " + str(x)
    if isinstance(x, str):
        return "str " + x
    return "other " + str(x)


def either(x: Stack | int | None) -> str:
    if isinstance(x, list):
        return f"list {x} {len(x)}"
    if x is None:
        return "none"
    return f"int {x + 1}"


n = len(sys.argv)
t = Table({"a": n})
t["b"] = 5
w = Words(["x"])
w.add("y")
w.discard("x")
name = Name("bob")
m = Meters(2.5)
c = Count(41)
everything: list[Any] = [Stack([n]), t, w, name, m, c, [1], {}, {2}, "s", 1, 1.5]
for thing in everything:
    print(look(thing), "|", see(thing))
print(either(Stack([1])), either(3), either(None))
print(t.total(), t["a"], t.get("z"), t.get("a", 7), "a" in t, len(t), list(t), dict(t), t == {"a": n, "b": 5}, t)
for key, value in t.items():
    print(key, value, end=";")
for key in t:
    print(key, end=",")
del t["a"]
t["b"] += 1
print(t, t | {"q": 1}, t.setdefault("w", 3), t.pop("b"), t, bool(t), {**t, "z": 0})
print(w, w | {"z"} == {"y", "z"}, w & {"y"}, "y" in w, len(w), sorted(w), w == {"y"}, w <= {"y", "k"}, Words())
print(name, name.shout(), name + "x", name * 2, name[0], name[1:], len(name), name == "bob", name.title(), f"{name:>5}|", name < "c", "b" in name, {name: 1}[Name("bob")], hash(name) == hash("bob"))
print(m, m + 1, m * 2, 1 + m, -m, abs(m), m > 2, m == 2.5, round(m), int(m), float(m), f"{m:.2f}", m / 2, max(m, Meters(3.0)), {m: 1})
print(c, c + 1, 1 + c, c * c, c // 2, c / 2, c % 5, -c, c == 41, c < 50, f"{c:05}", hash(c), bool(c), range(c)[0], [10, 20][Count(1)], str(c), c.bit_length(), type(c + 1).__name__)
