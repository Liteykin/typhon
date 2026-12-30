"""New objects that a conditional expression passes on as an `Any`, and that nothing else keeps."""

import sys
from typing import Any


class Told:
    def act(self) -> str:
        return f"told {len(sys.argv)}"

    def parts(self) -> list[int]:
        return [len(sys.argv), 2]


class Silent:
    def act(self) -> None:
        return None


def acted(value: Any) -> Any:
    found = value.act()
    return value if found is None else found


def parts_or(value: Any, other: Any) -> Any:
    found = value.parts()
    return found if found else other


def text_or(number: int, other: Any) -> Any:
    text = f"number {number}"
    return other if number < 0 else text


def shorter(number: int, other: Any) -> Any:
    text = f"{number}" * 3
    picked: Any = text if len(text) < 6 else other
    return [picked, picked]


thing: Any = Told()
silent: Any = Silent()
print(acted(thing), acted(silent) is silent)
print(parts_or(thing, None), text_or(len(sys.argv), 1.5), text_or(-len(sys.argv), 1.5))
print(shorter(len(sys.argv), "long"), shorter(100 * len(sys.argv), "long"))
print([acted(value) for value in [thing, thing]], {"text": text_or(3, None)})
