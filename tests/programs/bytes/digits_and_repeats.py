"""Digits for bytes, bytes from digits, and what is repeated."""
import binascii

data = bytes(range(200, 256)) + b"abc" * 30
for size in (0, 1, 2, 3, 15, 16, 17, 33, 100):
    part = data[:size]
    print(part.hex(), bytearray(part).hex(":"), part.hex("-", 3), part.hex(b" ", -4), memoryview(part).hex())
    print(binascii.hexlify(part, b"."), binascii.b2a_hex(part), memoryview(part).hex("/", 5))
    assert bytes.fromhex(part.hex()) == part and bytes.fromhex(part.hex(" ", 2)) == part
    assert bytearray.fromhex(part.hex("\n")) == part and bytes.fromhex(part.hex().encode()) == part
for sep in ("", "ab", "é"):
    try:
        print(b"ab".hex(sep))
    except ValueError as error:
        print(error)
digits = "ab" * 40
for text in ("a", "ab c", "ab g", "a bc", " ab\t\n\r\f\vcd ", "ab\x1ccd", "ab\u00a0cd", "\u0661a", "a\u0661",
             "ab é", "", " ", "ag", "a ", digits + "x", digits + "cx", digits + "c",
             digits[:-1] + "g" + digits):  # fmt: skip
    try:
        print(bytes.fromhex(text), bytearray.fromhex(text))
    except ValueError as error:
        print(repr(text), error)
print(b"\0" * 5, bytearray(7), [1, 2, 3] * 5, [[1]] * 3, ["ab", "c"] * 4, bytes(3) * 0, [1.5] * -1)
