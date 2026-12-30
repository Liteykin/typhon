"""`xs[::2] = ...` with another number of items."""

xs = [1, 2, 3, 4, 5]
xs[::2] = [7, 8, 9]
print(xs)
xs[::2] = [7, 8]
