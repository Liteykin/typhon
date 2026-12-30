"""A number that doesn't fit into a `memoryview`."""

buffer = bytearray(4)
view = memoryview(buffer).cast("h")
for number in [-32768, 32767, 32768]:
    view[0] = number
    print(buffer)
