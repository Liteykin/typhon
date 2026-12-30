"""Bytes that aren't a whole count of larger numbers."""

for size in [8, 6]:
    print(memoryview(bytes(size)).cast("I").tolist())
