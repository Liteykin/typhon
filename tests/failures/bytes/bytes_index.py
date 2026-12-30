"""`index` of bytes that aren't there."""


def place(data: bytearray, part: bytes) -> int:
    return data.index(part)


print(place(bytearray(b"abc"), b"c"))
print(place(bytearray(b"abc"), b"d"))
