"""`view[i]` beyond the end of a `memoryview`."""

view = memoryview(b"abcdef")[1:4]
for i in [0, -3, 2, 3]:
    print(view[i])
