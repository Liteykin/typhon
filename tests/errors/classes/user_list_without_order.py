"""A list of objects without an order can not be sorted."""

from collections import Counter, UserList


class Node:
    pass


class Nodes(UserList[Node]):
    pass


nodes = Nodes([Node()])
print(len(nodes), Counter("a"))
nodes.sort()
other: UserList[Node] = UserList()
other.sort()
print(other < other)
