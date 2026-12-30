"""Values of every type go through `Any` and `object`, and come back out of them."""

from typing import Any


class Point:
    def __init__(self, x: int, y: int) -> None:
        self.x = x
        self.y = y

    def __repr__(self) -> str:
        return f"Point({self.x}, {self.y})"

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Point):
            return NotImplemented
        return self.x == other.x and self.y == other.y


def log(value: object) -> None:
    print("log:", value)


def show(*parts: Any) -> None:
    print(*parts)


def kind(value: object) -> str:
    if value is None:
        return "nothing"
    if isinstance(value, bool):
        return "bool"
    if isinstance(value, int):
        return f"int {value + 1}"
    if isinstance(value, str):
        return "text " + value.upper()
    if isinstance(value, list):
        return f"list of {len(value)}: " + ", ".join(kind(item) for item in value)
    if isinstance(value, dict):
        return "dict " + ", ".join(f"{key}={kind(item)}" for key, item in value.items())
    if isinstance(value, Point):
        return f"point {value.x}"
    return "something else: " + repr(value)


log(1)
log("a")
log([1, 2])
log(None)
log(Point(1, 2))
log(2.5)
log((1, "x"))
show(1, "a", 2.5, None, [1, "b"], {"a": 1}, Point(3, 4))
several: list[object] = [1, True, "abc", 2.5, None]
for each in several:
    print(kind(each))
print(kind([1, "a", [None, True]]))
print(kind({"a": 1, "b": {"c": "d"}, "e": [1.5]}))
print(kind(Point(5, 6)))
settings: dict[str, Any] = {"name": "x", "size": 3, "tags": ["a", "b"], "inner": {"deep": True}, "nothing": None}
settings["new"] = 2.5
settings["point"] = Point(1, 1)
print(settings, len(settings))
name: str = settings["name"]
size: int = settings["size"]
print(name.upper(), size + 1, settings["size"] == 3, settings["name"] == 3)
for key, value in settings.items():
    print(key, value, isinstance(value, str))
items: list[Any] = [1, "a", None]
items.append([2, 3])
items += ["z"]
print(items, items[3], "a" in items, items.index("z"), items == [1, "a", None, [2, 3], "z"])


def pick(flag: bool) -> Any:
    if flag:
        return 1
    return "text"


number: int = pick(True)
text: str = pick(False)
print(number + 1, text + "!")
