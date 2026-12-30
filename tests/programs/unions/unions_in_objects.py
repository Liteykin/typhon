"""Attributes and keys with several types, which are set, compared and printed."""

from dataclasses import dataclass


@dataclass
class Point:
    x: int | float
    name: int | str | None = None


class Box:
    def __init__(self, value: int | str) -> None:
        self.value: int | str = value

    def show(self) -> str:
        if isinstance(self.value, int):
            return "#" * self.value
        return self.value


p = Point(1)
print(p, Point(1.5, "a"), Point(1, 3))
print(p == Point(1), p == Point(1.0), p == Point(2), p == Point(1, "a"))
p.name = "hello"
print(p)
p.name = None
print(p.name is None, p)
b = Box(3)
print(b.show())
b.value = "text"
print(b.show(), b.value)
d: dict[str, int | str] = {"a": 1, "b": "two"}
d["c"] = 3
print(d, d["a"], d["b"])
for key, value in d.items():
    if isinstance(value, str):
        print(key, value.upper())
    else:
        print(key, value * 2)
e: dict[int | str, int] = {1: 2, "x": 3}
print(e[1], e["x"], 1 in e, "y" in e)
e["y"] = 5
print(e)
s: set[int | str] = {1, "a", 1}
print(len(s), 1 in s, "a" in s, "b" in s)
got = d.get("zz")
print(got)
got = d.get("b")
print(got)
