"""What is equal to a text, a number or an enum member isn't None."""

from __future__ import annotations

import enum
import re


class Color(enum.Enum):
    RED = 1
    BLUE = 2


class Everything:
    """It is equal to all that there is."""

    def __eq__(self, other: object) -> bool:
        return True


class Node:
    def __init__(self, kind: str | None, next: Node | None = None) -> None:
        self.kind = kind
        self.next = next


def size(text: str) -> int:
    return len(text)


def by_text(kind: str | None, other: str) -> list[int]:
    found: list[int] = []
    if kind == "a":
        found.append(size(kind))
    if kind == "a" or "bc" == kind:
        found.append(size(kind) + 10)
    if kind in ("a", "bc", other):
        found.append(size(kind) + 20)
    if not (kind != other):
        found.append(size(kind) + 30)
    if kind != other:
        return found
    return found + [size(kind) + 40]


def by_number(number: int | None, color: Color | None, numbers: list[int]) -> str:
    text = str(number + 1) if number == 3 else "?"
    if number not in numbers:
        return text
    return f"{text} {number * 2} {color.name if color == Color.RED else '-'}"


def of_node(node: Node) -> int:
    while node.next is not None:
        node = node.next
    return size(node.kind) if node.kind == "end" else -1


print(by_text("a", "x"), by_text("bc", "bc"), by_text("dd", "dd"), by_text(None, "a"))
print(by_number(3, Color.RED, [3]), by_number(4, Color.BLUE, [4]), by_number(None, None, [1]), by_number(5, None, []))
print(of_node(Node("a", Node("end"))), of_node(Node("end", Node(None))))
thing: Everything | None = Everything()
print(thing == Everything(), thing == "a")
match = re.match(r"(?P<word>[a-z]+)|(?P<number>\d+)", "12")
assert match is not None
kind = match.lastgroup
assert kind == "word" or kind == "number"
print(size(kind), match[kind])
