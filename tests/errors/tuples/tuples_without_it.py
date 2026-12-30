"""`count` and `index` of a tuple with something that it can't have."""

point = (1, 2.5)
print(point.count("a"), point.index(), point.index(2.5, 1))
