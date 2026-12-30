"""`sum` of lists without a start, and of texts."""

xs = [[1], [2]]
base = [0]
print(sum(xs, base))
print(sum(xs))
print(sum(["a", "b"]))
print(sum(xs, [""]))
