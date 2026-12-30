"""How many arguments a list and a dictionary give is known only while the program runs."""


def one(first: int, *, scale: int) -> int:
    return first * scale


def two(first: int, *, scale: int, shift: int) -> int:
    return first * scale + shift


def show(values: list[int], names: dict[str, int]) -> None:
    try:
        print(one(*values, scale=2))
    except TypeError as error:
        print(error)
    try:
        print(two(*values, scale=2, shift=3))
    except TypeError as error:
        print(error)
    try:
        print(two(*values, **names))
    except TypeError as error:
        print(error)


show([5], {"scale": 2, "shift": 1})
show([5, 6, 7], {"scale": 2, "shift": 1})
show([5], {"scale": 2})
show([], {"scale": 2, "shift": 1})
