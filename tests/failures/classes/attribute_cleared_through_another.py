"""`node.left` is `None` again, because another name for `node` has changed it."""

from __future__ import annotations

import sys


class Node:
    def __init__(self, value: int) -> None:
        self.value = value
        self.left: Node | None = None

    def double(self) -> int:
        return self.value * 2


def main() -> None:
    node = Node(1)
    node.left = Node(2)
    other = node
    if len(sys.argv) > 0:
        other.left = None
    print(node.left.double())


main()
