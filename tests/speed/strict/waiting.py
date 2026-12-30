"""A queue that a `deque` keeps: numbers come in at one end and leave at the other."""

from collections import deque


def run(rounds: int, size: int) -> int:
    line: deque[int] = deque(range(size))
    total = 0
    for i in range(rounds):
        line.append(i & 1023)
        gone = line.popleft()
        assert 0 <= gone <= 1_000_000 and 0 <= total <= 1_000_000_000_000
        total += gone
        if i % 64 == 0:
            line.append(total & 255)
        elif i % 64 == 32:
            last = line.pop()
            assert 0 <= last <= 1_000_000
            total += last
    left = len(line)
    assert left <= 1_000_000_000
    return total + left


try:
    print(run(20_000_000, 100))
except (IndexError, ValueError) as error:
    print(error)
