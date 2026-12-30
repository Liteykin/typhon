from __future__ import annotations
from typing import TYPE_CHECKING
import tree

if TYPE_CHECKING:
    from tree import Walker


class Node:
    def __init__(self, value: int) -> None:
        self.value = value
        self.children: list[Node] = []
        self.walker: Walker | None = None

    def depth(self) -> int:
        return tree.deepest(self)
