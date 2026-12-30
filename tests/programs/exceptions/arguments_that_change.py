"""An exception makes its text from its arguments when somebody looks at it."""

import sys
import traceback
from dataclasses import dataclass
from typing import Any


class Loud:
    def __init__(self, name: str) -> None:
        self.name = name

    def __str__(self) -> str:
        print("str of", self.name)
        return self.name

    def __repr__(self) -> str:
        print("repr of", self.name)
        return f"Loud({self.name!r})"


class Broken:
    def __repr__(self) -> str:
        raise OSError("no text")


@dataclass(frozen=True)
class Box:
    items: list[int]


class Passed(Exception):
    def __init__(self, items: list[int], text: str | None = None) -> None:
        super().__init__(items)
        self.items = items
        if text is not None:
            super().__init__(text)


class Kept(Exception):
    def __init__(self, items: list[int]) -> None:
        self.items = items


class Told(Kept):
    def __str__(self) -> str:
        return f"told {self.items}"


class Both(Passed, KeyError):
    pass


class Typed[T](Exception):
    def __init__(self, item: T) -> None:
        super().__init__(item)
        self.item = item


def show(*errors: BaseException) -> None:
    for error in errors:
        print(str(error), repr(error))


def fails(node: Loud) -> None:
    raise ValueError(node)


n = len(sys.argv)
items = [n]
anything: Any = items
thing: object = items
several: list[list[int] | str | None] = [items, "text", None]
errors = [
    ValueError(items),
    ValueError("two", items),
    KeyError(items),
    IndexError((n, items)),
    TypeError({n: items}),
    RuntimeError(Box(items)),
    RuntimeError(ValueError(items)),
    LookupError(anything),
    LookupError(thing),
    Passed(items),
    Passed(items, "another"),
    Kept(items),
    Told(items),
    Both(items),
    Typed(items),
    Typed("plain"),
    ExceptionGroup("all", [ValueError(items), KeyError(items)]),
]
errors += [ValueError(each) for each in several]
items.append(n + 1)
show(*errors)
items.clear()
show(*errors[:4])
print(traceback.format_exception_only(errors[0]))

loud = ValueError(Loud("a"))
print("made")
print(str(loud))
print(repr(loud))
node = Loud("b")
try:
    fails(node)
except ValueError as error:
    node.name = "c"
    print(error)

try:
    raise ValueError(Broken())
except ValueError as error:
    print("nobody looked")
    try:
        print(error)
    except OSError as other:
        print("looked:", other)

try:
    assert not several, several
except AssertionError as error:
    several.pop()
    print(error, repr(error))
