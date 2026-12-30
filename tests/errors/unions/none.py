"""Attributes of a value that can be `None`, with and without a test before."""

from __future__ import annotations


class Node:
    def __init__(self, value: int, next: Node | None) -> None:
        self.value = value
        self.next = next

    def second(self) -> int:
        return self.next.value


def last(node: Node | None) -> Node:
    if node == None:
        print("empty")
    while node.next is not None:
        node = node.next
    return node


def is_long(node: Node) -> bool:
    if node.next is not None:
        node.next = node.next.next
        return node.next.value > 2
    return False


start = Node(1, Node(2, None))
end = start
while end is not None:
    end = end.next
print(start, last(start).value, is_long(start), start.next.value)
