"""`__class__` and `__dict__` in a program with `weakref.proxy`."""

import weakref


class Node:
    size = 1


node = Node()
print(weakref.proxy(node).size, node.__dict__)
print(node.__class__)
