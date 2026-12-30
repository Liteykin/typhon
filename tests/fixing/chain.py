"""`None` and missing types in a linked list, which `--fix` can repair or not."""

import sys


class Node:
    def __init__(self, value: int, next: "Node | None" = None) -> None:
        self.value = value
        self.next = next


class Chain:
    def __init__(self) -> None:
        self.head: Node | None = None

    def add(self, value: int):
        self.head = Node(value, self.head)

    def first(self):
        return self.head.value

    def second(self) -> int:
        return self.head.next.value

    def double(self) -> int:
        total = self.head.value
        total += self.head.next.value
        return total


def start():
    found = None
    for word in sys.argv:
        found = word
    return found.upper()


chain = Chain()
chain.add(3)
chain.add(4)
print(chain.first(), chain.second(), chain.double(), len(start()) > 0)
