"""The place says what an object of a generic class has in it, also when it is not the first one."""

from collections import defaultdict, deque

queue: deque[str] = deque([])
queue.append("a")
print(queue)
queue = deque()
queue.append("b")
print(queue)

maybe: defaultdict[str, list[int]] | None = None
for number in range(3):
    if maybe is None:
        maybe = defaultdict(list)
    maybe["n"].append(number)
if maybe is not None:
    print(maybe["n"])


class Stack[T]:
    def __init__(self, items: list[T]) -> None:
        self.items = items


def size(is_there: bool) -> int:
    stack: Stack[str] | None = None
    if is_there:
        stack = Stack([])
    return -1 if stack is None else len(stack.items)


print(size(True), size(False))
