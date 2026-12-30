"""`+=` with what isn't a list or has other items."""

xs = [1]
xs += 5
xs += "ab"
xs += (1, "a")
xs += (1.5,)
xs -= [1]
xs *= range(2)
t = "a"
t += range(3)
n = 1
n += (x for x in [1])
