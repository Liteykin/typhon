"""Conway's game of life on a field without borders: sets and dictionaries of tuples."""


def step(cells: set[tuple[int, int]]) -> set[tuple[int, int]]:
    near: dict[tuple[int, int], int] = {}
    for x, y in cells:
        for dx in range(-1, 2):
            for dy in range(-1, 2):
                if dx != 0 or dy != 0:
                    place = (x + dx, y + dy)
                    near[place] = near.get(place, 0) + 1
    return {place for place, count in near.items() if count == 3 or count == 2 and place in cells}


cells = {(x, y) for x in range(100) for y in range(100) if (x * x + y * 3) % 7 < 3}
for _ in range(30):
    cells = step(cells)
print(len(cells), sum(x for x, y in cells), sum(y for x, y in cells))
