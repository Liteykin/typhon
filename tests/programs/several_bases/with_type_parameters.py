"""Bases with type parameters."""
from typing import Generic, TypeVar

T = TypeVar("T")
K = TypeVar("K")


class Stack(Generic[T]):
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> None:
        self.items.append(item)

    def pop(self) -> T:
        return self.items.pop()


class Sized:
    def __init__(self) -> None:
        super().__init__()
        self.limit = 10

    def is_big(self) -> bool:
        return self.limit > 100


class Numbers(Sized, Stack[int]):
    def total(self) -> int:
        return sum(self.items)


class Logged(Generic[K]):
    log: list[str]

    def note(self, key: K) -> K:
        self.log.append(repr(key))
        return key


class Words(Stack[str], Logged[int]):
    def __init__(self) -> None:
        super().__init__()
        self.log = []


numbers = Numbers()
numbers.push(3)
numbers.push(4)
print(numbers.total(), numbers.pop(), numbers.is_big(), numbers.limit)
words = Words()
words.push("w")
print(words.note(5), words.log, words.pop())


def drain(stack: Stack[str]) -> str:
    text = ""
    while stack.items:
        text += stack.pop()
    return text


words.push("a")
words.push("b")
print(drain(words))
print(isinstance(words, Stack), isinstance(words, Logged), isinstance(numbers, Sized))
