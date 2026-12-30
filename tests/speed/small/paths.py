"""The shortest way through a field with walls, with tuples as keys of a dictionary."""


def steps(size: int) -> int:
    """How far apart two corners of a field with walls are."""
    walls = {(x, y) for x in range(size) for y in range(size) if (x * 7 + y * 13) % 5 == 0 and x != y}
    far: dict[tuple[int, int], int] = {(0, 0): 0}
    queue = [(0, 0)]
    for x, y in queue:
        for dx, dy in [(1, 0), (0, 1), (-1, 0), (0, -1)]:
            place = (x + dx, y + dy)
            if 0 <= place[0] < size and 0 <= place[1] < size and place not in walls and place not in far:
                far[place] = far[x, y] + 1
                queue.append(place)
    return far.get((size - 1, size - 1), -1) + len(far)


print(steps(400))
