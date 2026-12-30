"""What a `Literal` can be decides what a test on it gives, also for a value that is one of two."""

from typing import Literal


def chosen(large: bool, size: Literal["a", "b"], sure: Literal["x"], raw: Literal[b"q"]) -> Literal["a", "b", "c"]:
    if not sure:
        return "c"
    if not raw:
        return "a"
    return size if large else "b"


def first(large: bool) -> Literal["a", "b"]:
    if ("a" if large else "b") == "a":
        return "a"
    return "b"


print(chosen(True, "a", "x", b"q"), chosen(False, "a", "x", b"q"), first(True), first(False))
