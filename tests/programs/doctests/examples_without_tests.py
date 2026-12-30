"""An example only shows what happens, so it needs no test for `None`.

>>> tree = make(3)
>>> tree.left.value, tree.left.left.value
(2, 1)
>>> tree.find(1).value
1
>>> tree.find(2).left.double()
2
>>> tree.left.right.value
Traceback (most recent call last):
    ...
AttributeError: 'NoneType' object has no attribute 'value'
>>> gone = tree.find(9)
>>> gone is None
True
>>> gone.double()
Traceback (most recent call last):
    ...
AttributeError: 'NoneType' object has no attribute 'double'
>>> tree.left = None
>>> tree.left.left
Traceback (most recent call last):
    ...
AttributeError: 'NoneType' object has no attribute 'left'
>>> maybe(True)[1]
2
>>> maybe(False)[1]
Traceback (most recent call last):
    ...
TypeError: 'NoneType' object is not subscriptable
>>> maybe(True).count(2)
1
"""

from __future__ import annotations

import doctest


class Node:
    def __init__(self, value: int) -> None:
        self.value = value
        self.left: Node | None = None
        self.right: Node | None = None

    def double(self) -> int:
        return self.value * 2

    def find(self, value: int) -> Node | None:
        if self.value == value:
            return self
        return self.left.find(value) if self.left is not None else None


def make(n: int) -> Node | None:
    if n == 0:
        return None
    node = Node(n)
    node.left = make(n - 1)
    return node


def maybe(is_there: bool) -> list[int] | None:
    return [1, 2] if is_there else None


if __name__ == "__main__":
    print(doctest.testmod(verbose=True))
