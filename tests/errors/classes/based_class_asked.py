"""Asking for a class that a value lost where only a list was wanted."""

class Stack(list[int]):
    pass


def f(xs: list[int]) -> bool:
    return isinstance(xs, Stack)


print(f(Stack([1])), f([1]))
