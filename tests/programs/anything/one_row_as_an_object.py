"""The shortest program for it: the only value of an `object` is a tuple of any length."""


def show(value: object) -> str:
    return "tuple" if isinstance(value, tuple) else "no tuple"


def numbers(count: int) -> tuple[int, ...]:
    return tuple(range(count))


print(show(numbers(3)))
