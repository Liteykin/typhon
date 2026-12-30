"""A kept `range` with a step of zero."""

steps = [2, 1, 0]
kept: list[range] = []
for step in steps:
    kept.append(range(0, 4, step))
    print(kept)
