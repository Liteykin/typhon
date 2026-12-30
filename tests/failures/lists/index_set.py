"""`xs[i] = value` right after the last item."""

xs = [1, 2]
for i in [-1, 2]:
    xs[i] = 5
    print(xs)
