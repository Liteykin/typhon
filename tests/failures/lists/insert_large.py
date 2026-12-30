"""`insert` takes any place, but none that needs more than 64 bits."""

xs = [1, 2]
xs.insert(1000, 3)
print(xs)
xs.insert(10**30, 3)
