"""`del`, `+=` and `=` for slices of what can't be changed, and with other types."""

xs = [1, 2, 3, 4]
xs[1:2] += [5]
word = "abc"
word[0] = "x"
del word[1:]
pair = (1, 2)
del pair[0]
xs[1:2] = (3, 4)
xs[1:2] = 5
