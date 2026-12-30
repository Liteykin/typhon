"""`zip(*x)` of what isn't a list of lists."""

print(list(zip(*[1, 2])))
for x in zip(*3):
    print(x)
a, b = zip(*[(1, "a", 2.0)])
print(list(zip(*[(1, "a")])))
print(zip(*[{1}]))
