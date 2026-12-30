"""An empty dictionary for an `@overload` that takes one."""

from typing import overload


class Item:
    pass


class Shows:
    @overload
    def show(self, value: Item) -> None: ...
    @overload
    def show(self, value: dict[str, str]) -> None: ...
    @overload
    def show(self, value: list[int]) -> None: ...
    def show(self, value: Item | dict[str, str] | list[int]) -> None:
        print("item" if isinstance(value, Item) else value)


shows = Shows()
shows.show({"a": "b"})
shows.show({})
shows.show([])
shows.show(Item())
