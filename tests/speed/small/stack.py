"""A stack in a class, with a method for each step."""


class Stack:
    items: list[int]

    def __init__(self) -> None:
        self.items = []

    def push(self, x: int) -> None:
        self.items.append(x)

    def pop(self) -> int:
        return self.items.pop()


def run(rounds: int) -> int:
    stack = Stack()
    total = 0
    for i in range(rounds):
        stack.push(i)
        stack.push(i * 3)
        total += stack.pop()
        if i % 3 == 0:
            total -= stack.pop()
    return total + len(stack.items)


print(run(20_000_000))
