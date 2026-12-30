"""Objects in circles that end while a list is made from something that their `__del__` changes."""

import gc


class Node:
    def __init__(self, number: int) -> None:
        self.number = number
        self.next: Node | None = None

    def __del__(self) -> None:
        cache[self.number] = 5
        names.append("more")


cache: dict[int, int] = {}
names: list[str] = []


def ring(base: int) -> None:
    first = Node(base)
    last = first
    for number in range(1, 5):
        node = Node(base + number)
        last.next = node
        last = node
    last.next = first


def is_right(numbers: list[int], texts: list[str]) -> bool:
    return all(number == 5 or 0 <= number < 3000 for number in numbers) and all(text == "more" for text in texts)


def work() -> None:
    right = 0
    for turn in range(3000):
        ring(turn)
        cache[turn] = turn
        values = list(cache.values())
        doubled = [value * 2 for value in cache.values()]
        texts = [name for name in names]
        right += is_right(values, texts) and len(doubled) >= len(values)
        if len(names) > 50:
            names.clear()
            cache.clear()
    print(right)


work()
gc.collect()
print(all(value == 5 for value in cache.values()), all(name == "more" for name in names))
