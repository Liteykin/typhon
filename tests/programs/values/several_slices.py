"""Several slices in one index, which is a tuple of `slice` objects."""


class Grid:
    def __init__(self, width: int, height: int) -> None:
        self.rows = [[x + 10 * y for x in range(width)] for y in range(height)]

    def __getitem__(self, index: tuple[slice, slice]) -> list[list[int]]:
        rows, columns = index
        return [row[columns] for row in self.rows[rows]]


class Seen:
    def __getitem__(self, index: tuple[int, slice, int]) -> str:
        return str(index)


grid = Grid(5, 4)
print(grid[1:3, ::2], grid[:, -1:], grid[2:, 1:2:1], grid[::-1, 0:1,])
print(Seen()[1, 2:3, 4], Seen()[0, :, 5], Seen()[0, ::7, 5])
