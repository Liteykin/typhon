"""A tuple with an `int` for a parameter that is a number with a decimal point or `None`."""


def numbers(first: float | None, second: float) -> str:
    return f"{first} {second}"


one: tuple[int, float] = (1, 2.5)
print(numbers(*one))
