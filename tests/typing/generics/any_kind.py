"""Containers and helpers that work for anything."""


class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next


class LinkedList:
    def __init__(self):
        self.head = None
        self.size = 0

    def add(self, value):
        self.head = Node(value, self.head)
        self.size += 1

    def to_list(self):
        out = []
        node = self.head
        while node is not None:
            out.append(node.value)
            node = node.next
        return out

    def reversed(self):
        result = LinkedList()
        node = self.head
        while node is not None:
            result.add(node.value)
            node = node.next
        return result


class Cache:
    def __init__(self, size):
        self.size = size
        self.items = {}
        self.order = []

    def get(self, key, make):
        if key in self.items:
            return self.items[key]
        value = make(key)
        self.items[key] = value
        self.order.append(key)
        if len(self.order) > self.size:
            oldest = self.order.pop(0)
            del self.items[oldest]
        return value


def choice(items):
    return items[len(items) // 2]


def swap(pair):
    a, b = pair
    return b, a


def chunks(items, size):
    return [items[i:i + size] for i in range(0, len(items), size)]


def first(items, default=None):
    return items[0] if items else default


def group(items, key):
    out = {}
    for item in items:
        out.setdefault(key(item), []).append(item)
    return out


def largest(items, key):
    best = None
    for item in items:
        if best is None or key(item) > key(best):
            best = item
    return best


def double(x):
    return x * 2


def show(title, box):
    print(title, box.to_list(), box.size)


numbers = LinkedList()
for i in range(3):
    numbers.add(i * i)
words = LinkedList()
words.add("one")
words.add("two")
show("numbers", numbers)
show("words", words.reversed())
lengths = Cache(2)
print(lengths.get("abc", len), lengths.get("de", len), lengths.get("f", len), lengths.order)
squares = Cache(3)
print(squares.get(4, lambda n: n * 0.5), squares.get(4, lambda n: n * 2.0))
print(choice([7]), choice(["x"]).upper())
print(swap((1, "a")), swap(("b", 2.5)))
print(chunks([1, 2, 3], 2), chunks(["a", "b", "c"], 2))
print(first([1, 2]), first(["a"]), first([], 3))
print(group([1, 2, 3], lambda n: n % 2), group(["a", "bb"], len))
print(largest(["a", "ccc", "bb"], len), largest([3, -5, 4], lambda n: -n))
print(double(2), double(2.5), double("ab"))
