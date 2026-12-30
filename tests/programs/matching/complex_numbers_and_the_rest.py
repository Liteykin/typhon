"""Patterns with a sum or a difference of numbers, and `_` as the last choice among others."""


def sign(number: complex) -> str:
    match number:
        case 1 - 2j:
            return "minus"
        case 1 + 2j:
            return "plus"
        case -3 - 1j:
            return "both"
    return "neither"


def size(number: int) -> str:
    match number:
        case 0:
            return "zero"
        case 1 | 2 | _:
            return "more"


print(sign(1 - 2j), sign(1 + 2j), sign(-3 - 1j), sign(5j))
print(size(0), size(1), size(7))
