"""The `KeyError` for an object shows what that looks like when somebody asks, and not before."""

import traceback
from dataclasses import dataclass

asked: list[int] = []


class Key:
    def __init__(self, n: int) -> None:
        self.n = n

    def __hash__(self) -> int:
        return 1

    def __repr__(self) -> str:
        asked.append(self.n)
        if self.n == 7:
            raise ValueError("this has no text")
        return f"Key({self.n})"


@dataclass(frozen=True)
class Pair:
    key: Key
    n: int


numbers: dict[Key, int] = {}
keys: set[Key] = {Key(3)}
several: dict[Key | int, str] = {5: "five"}
pairs: dict[tuple[int, Key], int] = {}
in_classes: dict[Pair, int] = {}


def look(n: int, how: int) -> int:
    key = Key(n)
    try:
        if how == 0:
            return numbers[key]
        if how == 1:
            return numbers.pop(key)
        if how == 2:
            del numbers[key]
        if how == 3:
            keys.remove(key)
        if how == 4:
            return len(several[key])
        if how == 5:
            return pairs[n, key]
        if how == 6:
            numbers[key] += 1
        if how == 7:
            return in_classes[Pair(key, n)]
        if how == 8:
            return len((several if n > 5 else numbers_as_text)[key])
    except KeyError as error:
        before = len(asked)
        if key.n != 7:
            key.n += 100
            print(how, error, repr(error), len(error.args), error.args[0] is key, before, end=" ")
        print(asked)
        asked.clear()
    return 0


numbers_as_text: dict[Key | int, str] = {}
for how in range(9):
    for n in 1, 7:
        look(n, how)


# Nobody looks at it


def is_there(key: Key) -> bool:
    try:
        numbers[key]
    except KeyError:
        return False
    return True


print(is_there(Key(7)), is_there(Key(8)), asked)


# Others get it


def outer(key: Key) -> int:
    try:
        return numbers[key]
    finally:
        key.n = 9


try:
    outer(Key(1))
except LookupError as error:
    print(type(error).__name__, error)
    lines = traceback.format_exception_only(error)
    print(lines)


# What can't change is as it was


for wrong in "a", "b'c":
    try:
        {"x": 1}[wrong]
    except KeyError as error:
        print(error, error.args)
try:
    {(1, "a"): 1}[2, "b"]
except KeyError as error:
    print(error, error.args)
print(asked)
