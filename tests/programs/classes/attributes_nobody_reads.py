"""Attributes that start as something empty, and that nobody ever reads. Then nothing has to say what could be in it."""

import queue
from collections import Counter, OrderedDict, deque


def nothing[T]() -> list[T]:
    return []


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> None:
        self.items.append(item)


class Line:
    def __init__(self, name: str) -> None:
        self.name = name
        self.waiting = deque()
        self.letters = Counter()
        self.order = OrderedDict()
        self.jobs = queue.Queue()
        self.later = nothing()
        self.stack = Stack()

    def reset(self) -> None:
        self.waiting = deque()


class Longer(Line):
    def __init__(self, name: str) -> None:
        super().__init__(name + "!")
        self.last = deque(maxlen=2)


def name_of(line: Line) -> str:
    return line.name


line = Line("a")
line.reset()
lines = [line, Longer("b")]
print(line.name, name_of(lines[1]), len(lines))


class Early:
    def __init__(self) -> None:
        self.count = 1
        return
        self.rest = deque()


print(Early().count)


class Pair[T]:
    def __init__(self, item: T) -> None:
        self.item = item
        self.others = deque()


print(Pair(1).item, Pair("a").item, Pair(1.5).item)


class Unused:
    def __init__(self) -> None:
        self.size = deque()


class Used:
    def __init__(self) -> None:
        self.size = 5


# The same name in another class makes no difference.
print(Used().size)
