"""A linked list with `__iter__`, `map`, and a function that merges two of them."""


class Link:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next


class LinkedList:
    def __init__(self, values=()):
        self.head = None
        self.length = 0
        for value in reversed(list(values)):
            self.push(value)

    def push(self, value):
        self.head = Link(value, self.head)
        self.length += 1

    def pop(self):
        if self.head is None:
            raise IndexError("pop from an empty list")
        value = self.head.value
        self.head = self.head.next
        self.length -= 1
        return value

    def __len__(self):
        return self.length

    def __iter__(self):
        link = self.head
        while link:
            yield link.value
            link = link.next

    def __contains__(self, value):
        return any(v == value for v in self)

    def reverse(self):
        before, link = None, self.head
        while link:
            link.next, before, link = before, link, link.next
        self.head = before

    def map(self, function):
        return LinkedList([function(v) for v in self])

    def __repr__(self):
        return "[" + " -> ".join(repr(v) for v in self) + "]"


def merge(a, b):
    out = []
    xs, ys = list(a), list(b)
    while xs and ys:
        out.append(xs.pop(0) if xs[0] <= ys[0] else ys.pop(0))
    return LinkedList(out + xs + ys)


numbers = LinkedList([5, 1, 4])
numbers.push(9)
print(numbers, len(numbers), 4 in numbers, 7 in numbers)
numbers.reverse()
print(numbers, numbers.pop(), numbers.map(lambda n: n * n))
print(merge([1, 4, 6], [2, 3, 9]))
