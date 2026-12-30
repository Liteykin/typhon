"""A `Literal` type where the text comes from outside, and may be none of its values."""

from typing import Literal

Mode = Literal["r", "w"]


def first(mode: Mode) -> int:
    if mode == "r":
        return 1
    if mode == "w":
        return 2
    raise ValueError(mode)


def second(mode: Mode) -> int:
    n = 0
    if mode == "r":
        n = 1
    elif mode == "w":
        n = 2
    return n


def third(mode: Mode) -> None:
    if mode == "r":
        text = "a"
        print(text)
    elif mode == "w":
        other = 3
        print(other)


def fourth(mode: Mode, n: int) -> int:
    while n > 0:
        if mode == "r":
            mode = "w"
            n -= 1
        elif mode == "w":
            mode = "r"
            n -= 2
    if mode == "r":
        return n
    elif mode == "w":
        return n * 10


def fifth(mode: Mode) -> int:
    if mode != "r":
        return 1
    elif mode not in ("w",):
        return 2


name = "x" + "y"
try:
    print(first(name))
except ValueError as e:
    print("no", e)
print(second(name), second("w"))
third(name)
third("r")
print(fourth("r", 3), fourth("w", 3))
print(fifth("r"), fifth("w"))
flags: Literal[0, 1] = 1
if flags == True:
    print("yes")
