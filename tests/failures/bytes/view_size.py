"""Another number of bytes for a part of a `memoryview`."""

buffer = bytearray(b"abcdef")
view = memoryview(buffer)
for part in [b"xy", b"xyz"]:
    view[1:3] = part
    print(buffer)
