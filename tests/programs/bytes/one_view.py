"""`memoryview` in a program without anything else like it."""

view = memoryview(b"abc")
print(view[1], bytes(view[1:]))
