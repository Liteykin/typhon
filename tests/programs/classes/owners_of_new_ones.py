"""What is still there after an object of the same type went away, and what isn't."""


class Node:
    def __init__(self, name: str, next: Node | None = None) -> None:
        self.name = name
        self.next = next


class Box:
    def __init__(self) -> None:
        self.items = [0] * 4
        self.rows = [[1], [2]]
        self.text = "box"

    def grow(self, n: int) -> int:
        # The list that goes away here can't be the one that is still in use.
        items = self.items
        items.extend([n] * len(items))
        items[0] += 1
        return len(items) + items[0]

    def swap(self, n: int) -> int:
        # Here it is, so the first one needs an owner of its own.
        items = self.items
        self.items = [n] * 3
        self.items = [n + 1] * 2
        return items[0] + len(items) + self.items[1]

    def through_another(self) -> int:
        # The row moves into a new list, and goes away with it.
        row = self.rows[-1]
        keeps = [self.rows.pop()]
        count = len(keeps)
        keeps = [[9]]
        return row[0] + count + len(keeps[0])

    def named(self, n: int) -> str:
        text = self.text
        for i in range(n):
            self.text = str(i) * 3
            text += self.text.upper()
        return text + self.text


def one_of_two(flag: bool, name: str) -> str:
    a = Node(name + "a")
    b = Node(name + "b")
    c = a if flag else b
    a = Node(name + "c")
    b = Node(name + "d")
    return c.name + a.name + b.name


def lists_of_two(flag: bool) -> int:
    a = [1, 2]
    b = [3, 4]
    c = a if flag else b
    a = [5, 6]
    b = [7, 8]
    c[0] += 1
    return c[0] * 100 + a[0] * 10 + b[0]


def chain(n: int) -> str:
    # A node leads to others of its class, so what goes away with it can be in use.
    first = Node("0")
    inside = first
    for i in range(1, n):
        first = Node(str(i), first)
        inside = first.next or first
    first = Node("last")
    return inside.name + first.name


def popped(xs: list[str]) -> str:
    end = xs[-1]
    taken = xs.pop()
    taken += "!"
    xs.append(taken)
    return end


box = Box()
for i in range(3):
    print(box.grow(i), box.swap(i))
print(box.through_another(), box.named(3))
print(one_of_two(True, "x"), one_of_two(False, "y"))
print(lists_of_two(True), lists_of_two(False))
print(chain(4))
texts = ["a" * 3, "b" * 5]
print(popped(texts), popped(texts), texts)
