"""How far each place of a field is from a corner, with a `deque` of the places to go on from."""

from collections import deque


def flood(size: int) -> int:
    walls = [(x * 7 + y * 13) % 11 == 3 for y in range(size) for x in range(size)]
    far = [-1] * (size * size)
    far[0] = 0
    line: deque[int] = deque([0])
    last = 0
    while line:
        place = line.popleft()
        last = far[place]
        x, y = place % size, place // size
        for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
            if 0 <= x + dx < size and 0 <= y + dy < size:
                to = (y + dy) * size + x + dx
                if far[to] < 0 and not walls[to]:
                    far[to] = last + 1
                    line.append(to)
    return last + sum(far)


print(flood(1500))
