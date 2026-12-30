"""Loops that follow a link from object to object, change it, and cut it."""


class Node:
    def __init__(self, link: "Node | None", n: int) -> None:
        self.link = link
        self.n = n


def last(first: Node | None) -> Node:
    if first is None:
        return Node(None, 0)
    p = first
    next = p.link
    while next is not None:
        p = next
        next = p.link
    p.n += 1
    return p


def last2(first: Node) -> Node:
    p = first
    next = p.link
    while next is not None:
        p = next
        next = p.link
    return p


print(last(Node(Node(None, 4), 3)).n, last2(Node(Node(None, 4), 3)).n)


class Tree:
    def __init__(self, key: int, left: "Tree | None" = None, right: "Tree | None" = None) -> None:
        self.key = key
        self.left = left
        self.right = right


def smallest(root: Tree) -> Tree:
    node = root
    while node.left is not None:
        node = node.left
    return node


def largest_even(root: Tree | None) -> int:
    best = -1
    while root is not None:
        if root.key % 2 == 1:
            root = root.left
            continue
        best = root.key
        if root.right is None:
            break
        root = root.right
    return best


def cut(first: Node) -> int:
    """Lets go of each object while the next one is still used."""
    count = 0
    next = first.link
    while next is not None:
        first.link = None
        first = next
        next = first.link
        count += first.n
    return count


# Nobody else has the first object, so it goes away while the loops are still looking.
print(smallest(Tree(5, Tree(3, Tree(1), Tree(4)), Tree(9))).key)
print(largest_even(Tree(4, Tree(1), Tree(9, Tree(6), None))))
print(cut(Node(Node(Node(None, 1), 2), 3)))
