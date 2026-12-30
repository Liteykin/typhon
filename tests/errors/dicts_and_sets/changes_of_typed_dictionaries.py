"""What a `TypedDict` can't do because of the keys that it needs."""

from typing import Any, TypedDict


class Empty(TypedDict): ...


class Options(TypedDict, total=False):
    size: int
    name: str


class Item(TypedDict):
    size: int


def change(empty: Empty, options: Options, item: Item, others: dict[str, int], unknown: Any) -> None:
    print(empty["size"])
    options.update(others)
    options.update(unknown)
    options.clear()
    item.clear()
    item.popitem()
    item.pop("size")
    del item["size"]
