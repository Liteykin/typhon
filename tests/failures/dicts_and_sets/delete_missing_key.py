"""`del d[key]` for a key that is already gone."""

d = {1: [2]}
del d[1]
print(d)
del d[1]
