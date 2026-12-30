"""Functions of a program can have the names of those that Python has."""


def zip(*numbers: int) -> int:
    return sum(numbers)


def map(text: str) -> str:
    return text + "?"


print(zip(*[1, 2]), zip(1, 2), map("a"))
