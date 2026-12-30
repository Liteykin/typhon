"""A queue that a `deque` keeps: numbers come in at one end and leave at the other."""

from collections import deque


def run(rounds: int, size: int) -> int:
    line: deque[int] = deque(range(size))
    total = 0
    for i in range(rounds):
        line.append(i & 1023)
        total += line.popleft()
        if i % 64 == 0:
            line.append(total & 255)
        elif i % 64 == 32:
            total += line.pop()
    return total + len(line)


print(run(20_000_000, 100))
