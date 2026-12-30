"""Arguments by name that a built-in function doesn't take, or not here."""

print(max(1, 2, default=5), min(1, 2, default=3))
print(max([1], default="a"), sorted([1], cmp=5), print(1, end=5, sep=3))
