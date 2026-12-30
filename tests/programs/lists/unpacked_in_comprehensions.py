"""`[*row for row in rows]`, which is new in Python 3.15."""

import sys

n = len(sys.argv)
rows = [[n, 2], [3], [], [4, 5, 6]]
print([*row for row in rows], {*row for row in rows}, list((*row for row in rows)), sum((*row for row in rows)))
print([*row for row in rows if len(row) > 1], [*range(k) for k in range(4)], [*word for word in ("ab", "c")])
tables = [{"a": n}, {"b": 2, "a": 3}, {}]
print({**table for table in tables}, {**table for table in tables if "b" not in table})
print([*[k, v] for table in tables for k, v in table.items()], sorted(*row for row in rows))
print([*row[:1] for row in rows], len([*row for row in rows]), max(*row for row in rows))


def flat(groups: dict[str, list[int]]) -> list[int]:
    return [*groups[name] for name in sorted(groups)]


def squares(n: int) -> list[int]:
    return [*(k * k for k in range(i)) for i in range(n)]


print(flat({"b": [3, 4], "a": [1, 2]}), squares(4), [*(a, b) for a, b in zip([1, 2], [3, 4])])
total = 0
for item in (*row for row in rows):
    total += item
print(total, any(*row for row in rows), [[*row for row in [r, r]] for r in rows[:2]])
