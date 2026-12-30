"""The names of the types of values that can have several, and functions that are compared."""

from collections.abc import Callable


class Box: ...


def name_of(value: int | str) -> str:
    return type(value).__name__


def name_of_list(value: int | list[int]) -> str:
    return type(value).__name__


def name_of_box(value: Box | None) -> str:
    return type(value).__name__


def add_one(number: int) -> int:
    return number + 1


def use(change: Callable[[int], int] | None, other: object) -> None:
    print(change(1) if change is not None else 0, callable(other))
    same: object = change
    print(change is same, same is None)


print(name_of(1), name_of("a"), name_of_list([1]), name_of_box(Box()), name_of_box(None))
use(add_one, add_one)
use(None, 5)
functions: list[Callable[[int], int]] = [add_one, lambda number: number * 2]
print([function(5) for function in functions], functions[0] is add_one)
