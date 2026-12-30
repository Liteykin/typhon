"""Classes that hold anything get a type parameter, and so do methods that take anything."""


class Box:
    def __init__(self, value):
        self.value = value

    def pair(self, other):
        return (self.value, other)

    def describe(self, note):
        print(note, self.value)
        return note


class Store:
    def __init__(self):
        self.count = 0

    def pick(self, items, at=0):
        self.count += 1
        return items[at]

    def twice(self, x):
        return [x, x]


class Tree:
    def __init__(self, key, value):
        self.key = key
        self.value = value
        self.left = None
        self.right = None

    def insert(self, key, value):
        if key == self.key:
            self.value = value
        elif key < self.key:
            if self.left is None:
                self.left = Tree(key, value)
            else:
                self.left.insert(key, value)
        elif self.right is None:
            self.right = Tree(key, value)
        else:
            self.right.insert(key, value)

    def items(self):
        out = []
        if self.left is not None:
            out += self.left.items()
        out.append((self.key, self.value))
        if self.right is not None:
            out += self.right.items()
        return out


def build(pairs):
    first, second = pairs[0]
    tree = Tree(first, second)
    for key, value in pairs[1:]:
        tree.insert(key, value)
    return tree


a = Box(1)
b = Box("x")
print(a.pair(2.5), b.pair([1]))
print(a.describe("n") + "!", b.describe(5) + 1)
s = Store()
print(s.pick([1, 2]), s.pick(["a", "b"], 1), s.twice(1), s.twice("q"), s.count)
print(build([(3, "c"), (1, "a"), (2, "b")]).items())
print(build([("x", 1.5), ("a", 2.5)]).items())
