"""Builds a binary tree and counts its nodes."""

from __future__ import annotations


class Tree:
    def __init__(self, left: Tree | None, right: Tree | None) -> None:
        self.left = left
        self.right = right


def make(depth: int) -> Tree:
    if depth == 0:
        return Tree(None, None)
    return Tree(make(depth - 1), make(depth - 1))


def count(tree: Tree) -> int:
    result = 1
    if tree.left is not None:
        result += count(tree.left)
    if tree.right is not None:
        result += count(tree.right)
    return result


def run(depth: int, rounds: int) -> int:
    total = 0
    for _ in range(rounds):
        total += count(make(depth))
    return total


print(run(16, 20))
