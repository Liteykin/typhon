"""Functions without types get them from the `Callable` that they are passed for."""

from collections.abc import Callable


def area(f: Callable[[float], float], start: float) -> float:
    return f(start)


def half(x):
    return x


def double(x):
    return x * 2


def apply(words: list[str], change: Callable[[str, int], str]) -> list[str]:
    return [change(word, at) for at, word in enumerate(words)]


def numbered(word, at):
    return f"{at}: {word}"


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> None:
        self.items.append(item)

    def pop(self) -> T:
        return self.items.pop()


print(area(half, 12.0), area(double, 12.0))
print(apply(["a", "b"], numbered))
mixed = Stack()
mixed.push(5)
mixed.push("python")
print(mixed.pop(), mixed.pop())
