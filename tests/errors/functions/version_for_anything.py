"""An `Any` doesn't say which version of a function it is for."""
from typing import Any, overload


@overload
def twice(x: int) -> int: ...
@overload
def twice(x: str) -> str: ...
def twice(x: int | str) -> int | str:
    return x * 2


class Shelf:
    @overload
    def find(self, key: int, more: str = "") -> int: ...
    @overload
    def find(self, key: str, more: str = "") -> str: ...
    def find(self, key: int | str, more: str = "") -> int | str:
        return key


def show(x: Any) -> None:
    print(twice(x))
    print(Shelf().find(more="", key=x))
    if isinstance(x, str):
        print(twice(x))


show("a")
