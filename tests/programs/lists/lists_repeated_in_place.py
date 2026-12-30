"""`xs *= n` for lists, tuples and texts, and who else sees it."""

xs = [1, 2]
ys = xs
xs *= 3
print(xs, ys, len(ys))
xs *= 0
print(xs, ys)
xs *= 5
ys.append(7)
ys *= True
xs *= -2 + 4
print(xs, ys)
words = ["a", "b"]
words *= 2
words[0] += "!"
words[1] *= 3
print(words)


class Grid:
    def __init__(self) -> None:
        self.cells = [0]
        self.rows = [[1], [2]]


grid = Grid()
same = grid.cells
grid.cells *= 4
grid.cells[2] = 9
print(same, grid.cells)
grid.rows *= 2
grid.rows[0].append(5)
grid.rows[1] *= 2
print(grid.rows)
nested = {"a": [1.5]}
nested["a"] *= 2
print(nested)
pair: tuple[int, ...] = (1, 2)
pair *= 2
print(pair)
count = 0
for x in [1, 2, 3]:
    xs *= 1
    count += len(xs)
    xs *= 2
print(count, len(xs))


def grow(items: list[int], times: int) -> None:
    items *= times


grow(xs, 2)
print(len(xs), len(ys))
