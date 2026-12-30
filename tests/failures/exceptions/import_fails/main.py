"""A file that is imported raises an exception."""

import tree
from node import Node
from later import *

root = Node(1)
root.children.append(Node(2))
print(tree.total(root), root.depth(), VERSION, double(4))
import failing
