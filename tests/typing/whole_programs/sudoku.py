"""Solves a sudoku by trying the place with the fewest choices."""

PUZZLE = """
53..7....
6..195...
.98....6.
8...6...3
4..8.3..1
7...2...6
.6....28.
...419..5
....8..79
"""


def read(text):
    return [[int(c) if c != "." else 0 for c in line] for line in text.split()]


def candidates(board, row, column):
    used = set(board[row])
    used.update(board[r][column] for r in range(9))
    top, left = row // 3 * 3, column // 3 * 3
    for r in range(top, top + 3):
        for c in range(left, left + 3):
            used.add(board[r][c])
    return [n for n in range(1, 10) if n not in used]


def next_empty(board):
    best = None
    for r in range(9):
        for c in range(9):
            if board[r][c] == 0:
                options = candidates(board, r, c)
                if best is None or len(options) < len(best[2]):
                    best = (r, c, options)
    return best


def solve(board, stats):
    stats["calls"] = stats.get("calls", 0) + 1
    empty = next_empty(board)
    if empty is None:
        return True
    row, column, options = empty
    for n in options:
        board[row][column] = n
        if solve(board, stats):
            return True
        board[row][column] = 0
    return False


def show(board):
    for i, row in enumerate(board):
        if i % 3 == 0 and i:
            print("------+-------+------")
        parts = [" ".join(str(n) for n in row[j : j + 3]) for j in (0, 3, 6)]
        print(" | ".join(parts))


def is_valid(board):
    wanted = set(range(1, 10))
    columns = [[row[i] for row in board] for i in range(9)]
    return all(set(line) == wanted for line in board + columns)


board = read(PUZZLE)
stats = {}
print(solve(board, stats), stats["calls"], is_valid(board))
show(board)
