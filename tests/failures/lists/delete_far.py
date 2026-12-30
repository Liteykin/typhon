"""`del xs[i]` beyond the end."""

xs = [1, 2]
for i in [-1, 1]:
    del xs[i]
    print(xs)
