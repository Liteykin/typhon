"""An empty tuple fits versions for tuples of any length."""
from typing import overload


@overload
def kind(x: tuple[int, ...]) -> int: ...
@overload
def kind(x: list[int]) -> str: ...
def kind(x: tuple[int, ...] | list[int]) -> int | str:
    return "list" if isinstance(x, list) else len(x)


print(kind(()), kind((1, 2)), kind([]), kind([3]))
