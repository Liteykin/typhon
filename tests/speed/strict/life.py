"""Conway's game of life on a field without borders: sets and dictionaries of tuples."""


def step(cells: set[tuple[int, int]]) -> set[tuple[int, int]]:
    near: dict[tuple[int, int], int] = {}
    for x, y in cells:
        assert -1_000_000 <= x <= 1_000_000 and -1_000_000 <= y <= 1_000_000
        for dx in range(-1, 2):
            for dy in range(-1, 2):
                if dx != 0 or dy != 0:
                    place = (x + dx, y + dy)
                    before = near.get(place, 0)
                    assert 0 <= before <= 8
                    near[place] = before + 1
    return {place for place, count in near.items() if count == 3 or count == 2 and place in cells}


cells = {(x, y) for x in range(100) for y in range(100) if (x * x + y * 3) % 7 < 3}
for _ in range(30):
    cells = step(cells)
across = down = 0
for x, y in cells:
    assert -1_000_000 <= x <= 1_000_000 and -1_000_000 <= y <= 1_000_000
    across += x
    down += y
print(len(cells), across, down)
