"""Classes inside of a class of another file, by each way to name them."""

import sys

import pack.tree
from pack import tree
from pack.tree import Tree
from pack.tree import Tree as T


class Named(Tree):
    class Label:
        text = "label"

    def label(self) -> str:
        return self.Label.text + str(self.Node(len(sys.argv)))


def main() -> None:
    t = Tree()
    for key in [5, 2, 8, 1, 9]:
        t.add(key)
    print(t.find(2), t.find(8))
    print(Tree.Node(1), tree.Tree.Node(2), pack.tree.Tree.Node(3), T.Node(4), Named.Node(5))
    print(Named().label(), type(t.find(2)))
    node: tree.Tree.Node = t.find(9)
    print(node)
    try:
        t.find(7)
    except tree.Tree.Missing as error:
        print(repr(error), type(error).__name__)


main()
