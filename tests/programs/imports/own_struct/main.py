"""A program with a file of its own that is called like a module of Python."""

import struct

print(struct.pack("<I", 7))
print(struct.Struct("<HH").size)
