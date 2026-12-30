"""The game of life with a set of the cells that live, and a function that watches."""


def parse(text):
    cells = set()
    for y, line in enumerate(text.strip().split("\n")):
        for x, c in enumerate(line):
            if c == "#":
                cells.add((x, y))
    return cells


def neighbours(cell):
    x, y = cell
    return [(x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1) if (dx, dy) != (0, 0)]


def step(cells):
    counts = {}
    for cell in cells:
        for other in neighbours(cell):
            counts[other] = counts.get(other, 0) + 1
    return {cell for cell, n in counts.items() if n == 3 or n == 2 and cell in cells}


def bounds(cells):
    xs = [x for x, _ in cells]
    ys = [y for _, y in cells]
    return min(xs), min(ys), max(xs), max(ys)


def draw(cells):
    if not cells:
        return "(empty)"
    left, top, right, bottom = bounds(cells)
    rows = []
    for y in range(top, bottom + 1):
        rows.append("".join("#" if (x, y) in cells else "." for x in range(left, right + 1)))
    return "\n".join(rows)


def run(cells, rounds, watch=None):
    seen = {}
    for i in range(rounds):
        if watch:
            watch(i, cells)
        cells = step(cells)
        seen[i] = len(cells)
    return cells, seen


GLIDER = """
.#.
..#
###
"""


def watcher(i, cells):
    print("round", i, len(cells))


cells, seen = run(parse(GLIDER), 4, watcher)
print(draw(cells))
print(seen)
print(draw(run(parse("##"), 2)[0]))
