"""Somebody has started to add types, and they stay as they are."""
from typing import Optional


class Stack:
    def __init__(self, limit: int = 10):
        self.items: list = []
        self.limit = limit

    def push(self, item) -> bool:
        if len(self.items) >= self.limit:
            return False
        self.items.append(item)
        return True

    def pop(self) -> Optional[str]:
        return self.items.pop() if self.items else None

    def peek(self, default: "Optional[str]" = None):
        return self.items[-1] if self.items else default


def fill(stack: Stack, words):
    return [stack.push(word) for word in words]


def drain(stack) -> list[str]:
    out = []
    while (item := stack.pop()) is not None:
        out.append(item)
    return out


def ratio(a: float, b):
    return a / b if b else 0.0


stack = Stack(limit=2)
print(fill(stack, ["a", "b", "c"]), stack.peek(), drain(stack), stack.peek("none"))
print(ratio(1.0, 4.0), ratio(3.0, 0.0))
