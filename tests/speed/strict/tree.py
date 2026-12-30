"""Builds a binary tree and counts its nodes."""

from __future__ import annotations


class Tree:
    def __init__(self, left: Tree | None, right: Tree | None) -> None:
        self.left = left
        self.right = right


def make(depth: int) -> Tree:
    assert depth >= 0
    if depth == 0:
        return Tree(None, None)
    return Tree(make(depth - 1), make(depth - 1))


def count(tree: Tree) -> int:
    result = 1
    if tree.left is not None:
        left = count(tree.left)
        assert 0 <= left <= 1_000_000_000_000
        result += left
    if tree.right is not None:
        right = count(tree.right)
        assert 0 <= right <= 1_000_000_000_000
        result += right
    return result


def run(depth: int, rounds: int) -> int:
    total = 0
    for _ in range(rounds):
        found = count(make(depth))
        assert 0 <= found <= 1_000_000_000_000 and total <= 1_000_000_000_000_000
        total += found
    return total


print(run(16, 20))
