"""Builds a linked list and turns it around."""

from __future__ import annotations


class Node:
    def __init__(self, value: int, next: Node | None) -> None:
        self.value = value
        self.next = next


def build(size: int) -> Node | None:
    first: Node | None = None
    for i in range(size):
        first = Node(i, first)
    return first


def reverse(node: Node | None) -> Node | None:
    done: Node | None = None
    while node is not None:
        rest = node.next
        node.next = done
        done = node
        node = rest
    return done


def total(node: Node | None) -> int:
    result = 0
    while node is not None:
        value = node.value
        assert 0 <= value <= 1_000_000_000 and result <= 1_000_000_000_000_000
        result += value
        node = node.next
    return result


def run(size: int, rounds: int) -> int:
    result = 0
    for _ in range(rounds):
        value = total(reverse(build(size)))
        assert 0 <= value and 0 <= result <= 1_000_000_000_000_000_000 - value
        result += value
    return result


print(run(10_000, 200))
