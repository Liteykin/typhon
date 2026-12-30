"""A list that is larger than any memory."""

xs = [0]
print(len(xs * 1000))
print(len(xs * 2**60))
