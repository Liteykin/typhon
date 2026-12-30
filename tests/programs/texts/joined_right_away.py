"""Joining the texts of a comprehension: each one is added to the result right away."""

import sys

ONE = len(sys.argv)
NAMES = {"a": "alpha", "ß": "sharp", "🐍": "snake"}


class Noisy:
    def __init__(self, name: str) -> None:
        self.name = name

    def __str__(self) -> str:
        print(f"({self.name})", end=" ")
        return self.name * ONE


def between() -> str:
    print("between", end=" ")
    return "-" * ONE


def items(count: int) -> list[int]:
    print("items", end=" ")
    return list(range(count))


def checked(number: int) -> str:
    if number == 3:
        raise ValueError(f"no {number}")
    return str(number)


def same(text: str) -> str:
    """The text itself is an item, and still there afterwards."""
    joined = "".join([text for _ in range(3)])
    return joined + "|" + text


def nested(rows: list[list[int]]) -> str:
    return "\n".join([", ".join([f"{cell:>3}" for cell in row if cell != 5]) for row in rows])


print("".join([NAMES.get(char, char) for char in "aßc🐍 é"]), "".join([char for char in "é🐍ß"][::-1]))
print(between().join([str(i) for i in items(4)]), between().join([str(i) for i in items(0)]) + "|")
print(between().join([str(i) for i in items(ONE)]), "".join([str(i) for i in items(ONE - 1)]) == "")
print("".join(["" for _ in range(3)]) == "", ",".join(["" for _ in range(3)]), "é".join(["" for _ in range(3)]))
print(", ".join([str(noisy) for noisy in [Noisy("a"), Noisy("b")]]))
print(same("x" * ONE), same("é"), same(""), same("long enough for a piece of memory of its own"))
print(nested([[1, 2, 3], [4, 5, 6], [], [5]]))
print("; ".join([f"{x}{y}" for x in "ab" for y in range(3) if y != 1]), "+".join(char for char in "xyz"))
print(len("".join([chr(65 + i % 26) * (i % 7) for i in range(100_000)])))
print(len(" ".join([chr(0x3B1 + i % 20) for i in range(100_000)]).encode()))
name = "né" * ONE
print("<" + "".join([char * 2 for char in name]) + ">", name + "-".join([name for _ in range(2)]) + name, name)
print(between() + between().join([str(noisy) for noisy in [Noisy("c"), Noisy("d")]]) + between(), "x" + "".join(["" for _ in ()]))
name = name + "+".join([(name := "y") + name for _ in range(ONE)])
print(name)
words = ["one", "two"]
print(" ".join([words.pop() for _ in range(2)]), words)
sep = "a"
print(sep.join([(sep := sep + "b") for _ in range(3)]), sep)
try:
    print("".join([checked(i) for i in range(5)]))
except ValueError as error:
    print(error)
