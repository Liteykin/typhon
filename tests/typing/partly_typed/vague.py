"""`list`, `Dict[str, Any]` and `Any` get the types that the program puts in."""

import math
from dataclasses import dataclass, field
from typing import Any, Dict, List, Optional


class Shelf:
    def __init__(self, names: list, sizes: Dict[str, Any]) -> None:
        self.names: List = names
        self.sizes: dict = sizes
        self.seen: set = set()

    def biggest(self) -> Any:
        best: Any = None
        for name in self.names:
            if best is None or self.sizes[name] > self.sizes[best]:
                best = name
        self.seen.add(best)
        return best

    def pairs(self) -> list:
        return [(name, self.sizes[name]) for name in self.names]


def total(values: List[Any], start: Any = 0) -> Any:
    for value in values:
        start += value
    return start


def nobody(x: Any) -> None:
    pass


shelf = Shelf(["a", "bb"], {"a": 1, "bb": 7})
print(shelf.biggest(), shelf.pairs(), shelf.seen)
print(total([1, 2, 3]), total(list(shelf.sizes.values())), math.sqrt(4.0))
