from dataclasses import dataclass


class Tree:
    class Missing(KeyError):
        pass

    @dataclass
    class Node:
        key: int
        left: "Tree.Node | None" = None
        right: "Tree.Node | None" = None

    def __init__(self) -> None:
        self.root: Tree.Node | None = None

    def add(self, key: int) -> None:
        self.root = self._add(self.root, key)

    def _add(self, node: Node | None, key: int) -> Node:
        if node is None:
            return Tree.Node(key)
        if key < node.key:
            node.left = self._add(node.left, key)
        else:
            node.right = self._add(node.right, key)
        return node

    def find(self, key: int) -> Node:
        node = self.root
        while node is not None and node.key != key:
            node = node.left if key < node.key else node.right
        if node is None:
            raise Tree.Missing(key)
        return node
