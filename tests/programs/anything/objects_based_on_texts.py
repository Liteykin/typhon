# Objects of classes based on a text or a number that an `Any` holds, where their base is wanted.
from typing import Any, NamedTuple

class Name(str):
    def shout(self) -> str:
        return self.upper()

class Size(int):
    pass

class Point(NamedTuple):
    x: int
    y: int

def pick(which: int) -> Any:
    items: list[Any] = [Name("ann"), "bo", Size(3), 4, Point(1, 2), (3, 4), None, 2.5]
    return items[which]

def text(value: str) -> str:
    return value + "!"

def number(value: int) -> int:
    return value + 1

def pair(value: tuple[int, int]) -> int:
    return value[0] + value[1]

def maybe(value: str | None) -> str:
    return "nothing" if value is None else value + "?"

def several(value: str | int) -> str:
    return f"<{value}>"

print(text(pick(0)), text(pick(1)), number(pick(2)), number(pick(3)), pair(pick(4)), pair(pick(5)))
print(maybe(pick(0)), maybe(pick(1)), maybe(pick(6)), several(pick(0)), several(pick(2)), several(pick(3)))
name: str = pick(0)
key: str = pick(1)
names: dict[str, int] = {name: 1, key: 2}
print(name, names, names["ann"], pick(0).shout(), "x" + pick(0), [text(pick(at)) for at in (0, 1)])
