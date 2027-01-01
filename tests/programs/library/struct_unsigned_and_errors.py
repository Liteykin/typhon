"""Unsigned 64-bit `struct` boundaries and partial-error zeroing in `pack_into`."""

import struct
import sys

one = len(sys.argv)
zero = one - 1

# ---- 64-bit unsigned boundary values (fast path <= 2**63 - 1 and wide path >= 2**63) ----

boundaries = [
    zero,
    one,
    (1 << 31) - one,
    1 << 32,
    1 << 62,
    (1 << 63) - one,
    1 << 63,
    (1 << 63) + one,
    (1 << 64) - 2 * one,
    (1 << 64) - one,
]

buf_le = bytearray(b"\xaa" * (len(boundaries) * 8 + 4))
buf_be = bytearray(b"\xaa" * (len(boundaries) * 8 + 4))
for i, value in enumerate(boundaries):
    struct.pack_into("<Q", buf_le, 2 + i * 8, value)
    got_le = struct.unpack_from("<Q", buf_le, 2 + i * 8)[0]
    packed_le = struct.pack("<Q", value)
    assert got_le == value and struct.unpack("<Q", packed_le)[0] == value
    assert bytes(buf_le[2 + i * 8 : 2 + (i + 1) * 8]) == packed_le
    struct.pack_into(">Q", buf_be, 2 + i * 8, value)
    got_be = struct.unpack_from(">Q", buf_be, 2 + i * 8)[0]
    packed_be = struct.pack(">Q", value)
    assert got_be == value and struct.unpack(">Q", packed_be)[0] == value
    assert bytes(buf_be[2 + i * 8 : 2 + (i + 1) * 8]) == packed_be
print("<Q", buf_le[:2].hex(), buf_le[-2:].hex(), len(boundaries))
print(">Q", buf_be[:2].hex(), buf_be[-2:].hex(), len(boundaries))

for bad in (-one, -(one << 70), 1 << 64, one << 70):
    buf = bytearray(b"\xee" * 12)
    try:
        struct.pack_into("<Q", buf, 2, bad)
        print("unexpected <Q", bad)
    except struct.error as err:
        print("<Q", bad, type(err).__name__, buf.hex())
    buf = bytearray(b"\xee" * 12)
    try:
        struct.pack_into(">Q", buf, 2, bad)
        print("unexpected >Q", bad)
    except struct.error as err:
        print(">Q", bad, type(err).__name__, buf.hex())

# ---- Partial-error tail zeroing for dense and non-dense formats ----


def show_failure(label: str, action: object) -> None:
    print(label, action)


# Dense `<2H`: fails on first vs second item.
for first, second in ((70000 * one, 1), (0x1234 * one, 70000 * one)):
    buf = bytearray(b"\xff" * 8)
    try:
        struct.pack_into("<2H", buf, 2, first, second)
    except struct.error as err:
        show_failure("<2H", (type(err).__name__, buf.hex()))

# Dense `<2Q`: fails on first vs second item (negative and > u64::MAX).
for first, second in ((-one, 1), (0x0102030405060708 * one, -one), ((1 << 63) + one, 1 << 64)):
    buf = bytearray(b"\xff" * 20)
    try:
        struct.pack_into("<2Q", buf, 2, first, second)
    except struct.error as err:
        show_failure("<2Q", (type(err).__name__, buf.hex()))

# Dense `<BQ`: small byte succeeds, unsigned 64 fails -> byte stays, tail zeroed.
for bad in (-one, 1 << 64):
    buf = bytearray(b"\xff" * 12)
    try:
        struct.pack_into("<BQ", buf, 1, 0x7A * one, bad)
    except struct.error as err:
        show_failure("<BQ", (type(err).__name__, buf.hex()))

# Dense `<Bf`: float overflow leaves first byte written and zeros tail.
buf = bytearray(b"\xff" * 8)
try:
    struct.pack_into("<Bf", buf, 1, 0x55 * one, 1e300 * one)
except OverflowError as err:
    show_failure("<Bf", (type(err).__name__, buf.hex()))

# Dense `<Bc`: bad char leaves first byte written and zeros tail.
buf = bytearray(b"\xff" * 6)
try:
    struct.pack_into("<Bc", buf, 1, 0x33 * one, b"ab" * one)
except struct.error as err:
    show_failure("<Bc", (type(err).__name__, buf.hex()))

# Non-dense `<BxH`: padding byte must be zeroed.
buf = bytearray(b"\xff" * 8)
struct.pack_into("<BxH", buf, 1, 0x11 * one, 0x2233 * one)
print("<BxH", buf.hex())

# Non-dense `<B?H`: raising `__bool__` must still leave tail cleared like CPython.
class BadBool:
    def __bool__(self) -> bool:
        raise ValueError("nope")


buf = bytearray(b"\xff" * 8)
try:
    struct.pack_into("<B?H", buf, 1, 0x44 * one, BadBool(), 0x1234 * one)
except ValueError as err:
    show_failure("<B?H", (str(err), buf.hex()))

# Repeated dense `<100Q`: success and mid-way failure.
vals = [i * one for i in range(99)] + [(1 << 63) + 5 * one]
big = bytearray(b"\xcc" * 804)
struct.pack_into("<100Q", big, 2, *vals)
print("<100Q ok", list(struct.unpack_from("<100Q", big, 2)) == vals, big[:2].hex(), big[-2:].hex())

bad_vals = [i * one for i in range(50)] + [-one] + [i * one for i in range(49)]
big = bytearray(b"\xcc" * 804)
try:
    struct.pack_into("<100Q", big, 2, *bad_vals)
except struct.error as err:
    print(
        "<100Q err",
        type(err).__name__,
        big[:2].hex(),
        struct.unpack_from("<Q", big, 2 + 49 * 8)[0],
        all(b == 0 for b in big[2 + 50 * 8 : 2 + 100 * 8]),
        big[-2:].hex(),
    )

# Negative offset with dense `<Q`.
buf = bytearray(b"\xaa" * 16)
struct.pack_into("<Q", buf, -8 * one, (1 << 63) + 7 * one)
print("neg", buf[:8].hex(), struct.unpack_from("<Q", buf, 8)[0])
