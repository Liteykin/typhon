"""`r[i]` beyond the end of a `range`."""

r = range(2, 9, 3)
for i in [0, -3, 2, 3]:
    print(r[i])
