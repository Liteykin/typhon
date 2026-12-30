"""Objects of a generic class that nothing tells the type of, or that get two of them."""


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> None:
        self.items.append(item)


unknown = Stack()
print(len(unknown.items))
two = Stack()
two.push(1)
two.push("a")
inside = {"a": Stack()}
print(len(inside["a"].items))
wrong = Stack[int, str]()
other = Stack[int]()
other.push("a")
