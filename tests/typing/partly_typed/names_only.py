"""Where nothing else says anything, a name often does. It is a guess, and marked as one."""


class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next
        self.parent = None

    def merge(self, other, is_deep):
        return self


class Expr:
    pass


class Add(Expr):
    def __init__(self, left, right):
        self.left = left
        self.right = right


class ParseError(Exception):
    def __init__(self, message, line_number):
        super().__init__(message)
        self.line_number = line_number


def repeat(text, count, max_width=None):
    return text * count


def show(names, verbose):
    pass


a = Node(1)
print(a.value)
