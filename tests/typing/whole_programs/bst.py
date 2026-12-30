"""A binary search tree with keys and values."""


class Node:
    def __init__(self, key, value):
        self.key = key
        self.value = value
        self.left = None
        self.right = None


class Tree:
    def __init__(self):
        self.root = None
        self.size = 0

    def insert(self, key, value):
        if self.root is None:
            self.root = Node(key, value)
            self.size = 1
            return
        node = self.root
        while True:
            if key == node.key:
                node.value = value
                return
            if key < node.key:
                if node.left is None:
                    node.left = Node(key, value)
                    break
                node = node.left
            else:
                if node.right is None:
                    node.right = Node(key, value)
                    break
                node = node.right
        self.size += 1

    def find(self, key, default=None):
        node = self.root
        while node:
            if key == node.key:
                return node.value
            node = node.left if key < node.key else node.right
        return default

    def height(self):
        return self._height(self.root)

    def _height(self, node):
        if node is None:
            return 0
        return 1 + max(self._height(node.left), self._height(node.right))

    def walk(self, visit):
        def go(node):
            if node:
                go(node.left)
                visit(node.key, node.value)
                go(node.right)

        go(self.root)

    def smallest(self):
        node = self.root
        if node is None:
            raise KeyError("empty")
        while node.left:
            node = node.left
        return node.key


tree = Tree()
for word in "the quick brown fox jumps over the lazy dog".split():
    tree.insert(word, len(word))
print(tree.size, tree.height(), tree.smallest())
print(tree.find("fox"), tree.find("cat"), tree.find("cat", -1))
found = []
tree.walk(lambda key, value: found.append(f"{key}={value}"))
print(found)
