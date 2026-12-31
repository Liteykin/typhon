"""Hexadecimal digits with a letter between groups of any width."""
import binascii

data = bytes(range(250, 256)) + b"typhon and python" * 3
for size in (0, 1, 2, 7, 8, 9, 57):
    for count in (1, 2, 3, 4, 5, 8, 100, 0, -1, -2, -3, -4, -100):
        print(size, count, data[:size].hex("-", count), binascii.hexlify(data[:size], b"\xff", count), end=" ")
        print(binascii.b2a_hex(bytearray(data[:size]), "\xe9", count) == binascii.hexlify(data[:size], b"\xe9", count))
print(data.hex(), len(bytes(100000).hex()), bytes(100000).hex(":")[-8:], bytearray(b"ab").hex(b" "))
for number, sep in enumerate(("", "ab", "\u20ac", "\xe9")):
    try:
        print(binascii.hexlify(b"ab", sep))
    except ValueError as error:
        print(number, error)
    try:
        print(b"ab".hex(sep))
    except ValueError as error:
        print(number, error)
