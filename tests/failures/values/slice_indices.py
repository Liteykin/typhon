"""`indices` for a length below zero."""

s = slice(-2, None)
for length in [5, 1, -1]:
    print(s.indices(length))
