"""Two tuples with a known length are added, and the sum goes where tuples of any length can be."""

import sys

SOME = (1, 2)
steps: tuple[int, ...] = SOME + SOME
print(steps, len(steps))


def longer(first: int) -> tuple[int, ...]:
    return (first,) + SOME


def add_to(either: tuple[int, ...] | dict[str, int]) -> int:
    match either:
        case tuple():
            either += (len(sys.argv),)
            return len(either)
        case _:
            return -len(either)


class Path:
    def __init__(self) -> None:
        self.words: tuple[str | int, ...] = ("a", 1) + (2, "b")


print(longer(5), sum(longer(5)))
print(add_to((1, 2, 3)), add_to({"a": 1}))
print(Path().words)
named: list[tuple[int, ...]] = [SOME, SOME + (3,), (0,) + SOME + SOME]
print(named, max(map(len, named)))
