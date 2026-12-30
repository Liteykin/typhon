"""An exception in a program without types: its lines are those of the file, not those with types."""

import json
import sys


class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next


class Stack:
    def __init__(self):
        self.head = None

    def push(self, value):
        self.head = Node(value, self.head)

    def pop(self):
        value = self.head.value
        self.head = self.head.next
        return value


def ratio(a, b=len("abc")):
    return a / (b - len(sys.argv) - 2)


stack = Stack()
for letter in json.loads('["a", "b"]'):
    stack.push(letter)
print(stack.pop(), stack.pop())
try:
    ratio(1)
except ZeroDivisionError as error:
    print(type(error).__name__)
stack.pop()
