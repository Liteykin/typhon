"""A stack in a class, with a method for each step."""


class Stack:
    items: list[int]

    def __init__(self) -> None:
        self.items = []

    def push(self, x: int) -> None:
        self.items.append(x)

    def pop(self) -> int:
        items = self.items
        assert items
        return items.pop()


def run(rounds: int) -> int:
    assert rounds <= 1_000_000_000_000
    stack = Stack()
    total = 0
    for i in range(rounds):
        stack.push(i)
        stack.push(i * 3)
        x = stack.pop()
        assert 0 <= x <= 1_000_000_000_000 and -1_000_000_000_000_000_000 <= total <= 1_000_000_000_000_000_000
        total += x
        if i % 3 == 0:
            x = stack.pop()
            assert 0 <= x <= 1_000_000_000_000
            total -= x
    assert -1_000_000_000_000_000_000 <= total <= 1_000_000_000_000_000_000
    return total + len(stack.items)


print(run(20_000_000))
