"""What `type(x) is ...` says holds in both sides of a choice."""

import sys


class Box:
    def __init__(self, value: int | str | list[str] | None) -> None:
        self.value = value


def a(box: Box) -> list[str]:
    if type(box.value) is str:
        return [box.value]
    return []


def b(box: Box) -> list[str]:
    return [box.value] if type(box.value) is str else []


def c(value: int | str | list[str] | None) -> list[str] | int | None:
    return [value] if type(value) is str else None


def d(box: Box) -> int | str | list[str] | None:
    return [box.value] if type(box.value) is str else box.value


def e(box: Box) -> int | str | list[str] | None:
    return [box.value] if isinstance(box.value, str) else box.value


word = sys.argv[0][:1] and "x"
print(a(Box(word)), b(Box(word)), c(word), d(Box(word)), e(Box(1)))
