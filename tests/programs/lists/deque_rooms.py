"""Several deques, lists and exceptions take the memory that others just gave back."""

from collections import deque


class Box:
    def __init__(self) -> None:
        self.items: list[int] = [1, 2, 3]


box = Box()


def fresh() -> list[int]:
    box.items = [9, 9]
    return [4]


class Odd(Exception):
    more: list[int] = fresh()


class Own(Exception):
    def __init__(self, n: int) -> None:
        super().__init__(f"own {n}")
        box.items = [n]


def first(b: Box) -> int:
    items = b.items
    odd = Odd()
    return items[0] + len(items) + odd.more[0]


def second(b: Box) -> int:
    items = b.items
    try:
        raise Own(7)
    except Own as error:
        print(error)
    return items[0] + len(items)


print(first(box), box.items)
print(second(box), box.items)

for limit in (None, 0, 1, 3, 8, 9):
    line: deque[str] = deque(maxlen=limit)
    for n in range(20):
        line.append(f"r{n}")
        if n % 3 == 0:
            line.appendleft(f"l{n}")
    print(limit, line, len(line))
    while len(line) > 2:
        print(line.popleft(), end=" ")
        if line:
            print(line.pop(), end=" ")
    print(line)
for step in ("append", "appendleft", "pop", "popleft", "both"):
    kept = deque([1, 2, 3])
    try:
        for each in kept:
            if step == "append":
                kept.append(each)
            elif step == "appendleft":
                kept.appendleft(each)
            elif step == "pop":
                kept.pop()
            elif step == "popleft":
                kept.popleft()
            else:
                kept.append(kept.pop())
    except RuntimeError as error:
        print(step, error, kept)
