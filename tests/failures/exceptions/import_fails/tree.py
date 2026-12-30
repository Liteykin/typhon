from __future__ import annotations
from node import Node


class Walker:
    def __init__(self) -> None:
        self.seen = 0

    def walk(self, node: Node) -> int:
        self.seen += 1
        node.walker = self
        return node.value + sum(self.walk(child) for child in node.children)


def total(node: Node) -> int:
    walker = Walker()
    return walker.walk(node) * 10 + walker.seen


def deepest(node: Node) -> int:
    return 1 + max([deepest(child) for child in node.children], default=0)
