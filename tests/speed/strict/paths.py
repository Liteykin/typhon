"""The shortest way through a field with walls, with tuples as keys of a dictionary."""


def steps(size: int) -> int:
    """How far apart two corners of a field with walls are."""
    assert 0 < size <= 1_000_000
    walls = {(x, y) for x in range(size) for y in range(size) if (x * 7 + y * 13) % 5 == 0 and x != y}
    far: dict[tuple[int, int], int] = {(0, 0): 0}
    queue = [(0, 0)]
    for x, y in queue:
        assert 0 <= x < size and 0 <= y < size
        next = far.get((x, y), 0)
        assert 0 <= next <= 1_000_000_000_000
        next += 1
        for dx, dy in [(1, 0), (0, 1), (-1, 0), (0, -1)]:
            assert -1 <= dx <= 1 and -1 <= dy <= 1
            place = (x + dx, y + dy)
            if 0 <= place[0] < size and 0 <= place[1] < size and place not in walls and place not in far:
                far[place] = next
                queue.append(place)
    last = far.get((size - 1, size - 1), -1)
    assert -1 <= last <= 1_000_000_000_000
    return last + len(far)


print(steps(400))
