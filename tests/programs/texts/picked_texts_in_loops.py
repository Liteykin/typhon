"""A text that a condition picked stays the same when the other one grows later: in a loop, or after branches."""

import sys


def before(n: int, other: str) -> None:
    line = str(n)
    first = line if n > 0 else other
    for i in range(2):
        line += "-"
    print(first, line)


def after_branches(n: int, other: str) -> str:
    text = f"a{n}"
    picked = text if n > 0 else other
    if n > 5:
        print("big")
        picked = other
    text += "b"
    return picked + "|" + text


def nested(n: int, other: str) -> None:
    line = str(n)
    kept = other
    for i in range(n):
        for j in range(2):
            kept = line if i == j else kept
            line += str(j)
        print(kept, line)


def swapped(n: int, a: str, b: str) -> None:
    x, y = a.title(), b.title()
    for i in range(n):
        z = x if i % 2 else y
        x, y = y, x
        x += "1"
        print(x, y, z)


def until(n: int, other: str) -> str:
    text = "s" * n
    seen = text if n > 1 else other
    while len(text) < 12:
        old = seen if len(text) % 2 else text
        text += "ab"
        seen = old if n > 2 else seen
    return seen + " " + text


def tried(n: int, other: str) -> str:
    text = str(n)
    first = text if n > 0 else other
    try:
        text += str(10 // (n - 3))
        text += "!"
    except ZeroDivisionError:
        text += "?"
    return first + " " + text


def of_two_types(n: int, other: str | list[int]) -> None:
    line = str(n)
    first = line if n > 0 else other
    line += "-"
    print(first, line)


def of_two_types_in_a_loop(n: int, other: str | list[int]) -> None:
    line = str(n)
    kept = other
    for i in range(3):
        kept = line if i == 1 else kept
        line += str(i)
    print(kept, line)


def of_any_type(n: int, other: object) -> None:
    line = str(n)
    first = line if n > 0 else other
    for _ in range(2):
        line += "."
    print(first, line)


n = len(sys.argv) + 2
for number in (0, n, n + 4):
    before(number, "o")
    print(after_branches(number, "o"))
    print(until(number, "o"))
    print(tried(number, "o"))
nested(n, "o")
swapped(n, "ab", "cd")
for number in (0, n):
    of_two_types(number, [number])
    of_two_types_in_a_loop(number, [number])
    of_any_type(number, None)
