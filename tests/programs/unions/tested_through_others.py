"""`root.left.left` after `root.left = Node(2)`, and what a change through another name does to it."""

from __future__ import annotations

import sys


class Node:
    def __init__(self, value: int) -> None:
        self.value = value
        self.left: Node | None = None
        self.right: Node | None = None


def total(node: Node | None) -> int:
    return 0 if node is None else node.value + total(node.left) + total(node.right)


def make(n: int) -> Node:
    root = Node(n)
    root.left = Node(2)
    root.right = Node(3)
    root.left.left = Node(4)
    root.left.right = Node(5)
    root.right.left = Node(6)
    root.right.right = Node(7)
    for i in range(n):
        root.left.left = Node(i)
        root.right.right.right = Node(i)
    return root


def ring() -> None:
    root = Node(1)
    root.left = root
    root.left.left = Node(5)
    print(root.left.value, root.left.left is None)
    root.right = Node(7)
    root.right.left = root
    root.right.left.right = Node(8)
    print(root.right.value, root.right.left is None)


print(total(make(len(sys.argv) + 2)))
ring()
