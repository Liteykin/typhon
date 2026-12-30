"""`zip` whose `strict` depends on the run."""

point = (1, 2.5)
print(list(zip([1], [2], strict=len(point) > 1)))
