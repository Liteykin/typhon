"""How far each place of a field is from a corner, with a `deque` of the places to go on from."""

from collections import deque


def flood(size: int) -> int:
    assert 0 < size <= 30_000
    walls = [(x * 7 + y * 13) % 11 == 3 for y in range(size) for x in range(size)]
    far = [-1] * (size * size)
    assert len(far) > 0
    far[0] = 0
    line: deque[int] = deque([0])
    last = 0
    while line:
        place = line.popleft()
        assert 0 <= place < len(far)
        last = far[place]
        assert 0 <= last <= 1_000_000_000
        x, y = place % size, place // size
        for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            if 0 <= x + dx < size and 0 <= y + dy < size:
                to = (y + dy) * size + x + dx
                assert 0 <= to < len(far) and to < len(walls)
                if far[to] < 0 and not walls[to]:
                    far[to] = last + 1
                    line.append(to)
    total = 0
    for each in far:
        assert -1 <= each <= 1_000_000_000 and -1_000_000_000 <= total <= 1_000_000_000_000_000
        total += each
    return last + total


try:
    print(flood(1500))
except (IndexError, ValueError) as error:
    print(error)
