"""`sum(rows, [])` joins lists and leaves them as they are."""

rows = [[1, 2], [3], [], [4, 5]]
print(sum(rows, []), rows)
flat = sum((row for row in rows if len(row) != 1), [0])
flat.append(9)
print(flat, rows)
print(sum([[x, x * 2] for x in range(3)], []))
words = {"a": ["x"], "b": ["y", "z"]}
print(sum(words.values(), []), sum([w * 2 for w in words.values()], start=["s"]))
empty: list[list[str]] = []
print(sum(empty, []), sum([empty, [["q"]]], []))
for i in range(3):
    print(len(sum([[i] * n for n in range(i + 1)], [])))
