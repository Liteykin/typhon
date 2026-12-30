"""Empty deques and counters in a list that get items of the wrong type."""

from collections import Counter, deque

one: list[deque[int]] = [deque(), 5]
two: dict[str, deque[int]] = {"a": deque(), 5: deque()}
three: list[deque[int]] = [deque(["a"]), deque()]
four: list[int] = [deque()]
five: list[deque[int]]
five = [deque(), 5]
five = [deque(), deque()]
counts: Counter[str] = Counter()
counts["a"] += 1.5
