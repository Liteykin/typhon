"""A linked list whose class for nodes is inside of it."""

import collections


class LinkedList:
    MAX = 10
    HALF = MAX // 2

    class Node:
        def __init__(self, value, next=None):
            self.value = value
            self.next = next

        def __repr__(self):
            return f"Node({self.value})"

    def __init__(self, limit=MAX):
        self.head = None
        self.limit = limit
        self.seen = collections.deque()

    def push(self, value):
        self.head = self.Node(value, self.head)
        self.seen.append(self.head)
        return self.head

    def find(self, value):
        node = self.head
        while node is not None:
            if node.value == value:
                return node
            node = node.next
        return None

    def all(self):
        nodes = []
        node = self.head
        while node:
            nodes.append(node)
            node = node.next
        return nodes


def show(node):
    print(node, node.value)


items = LinkedList()
for i in range(4):
    show(items.push(i))
print(items.find(2), items.find(9), items.all(), items.limit, LinkedList.HALF, len(items.seen))
