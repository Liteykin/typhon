"""The game of life with a list of rows, whose borders touch."""


class Grid:
    def __init__(self, rows, cols, alive=()):
        self.rows, self.cols = rows, cols
        self.cells = [[False] * cols for _ in range(rows)]
        for r, c in alive:
            self.cells[r][c] = True

    def neighbours(self, r, c):
        count = 0
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                if dr == 0 and dc == 0:
                    continue
                if self.cells[(r + dr) % self.rows][(c + dc) % self.cols]:
                    count += 1
        return count

    def step(self):
        new = Grid(self.rows, self.cols)
        for r in range(self.rows):
            for c in range(self.cols):
                n = self.neighbours(r, c)
                new.cells[r][c] = n == 3 or (self.cells[r][c] and n == 2)
        return new

    def __str__(self):
        return "\n".join("".join("#" if cell else "." for cell in row) for row in self.cells)


grid = Grid(6, 6, [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)])
for generation in range(4):
    grid = grid.step()
print(grid)
