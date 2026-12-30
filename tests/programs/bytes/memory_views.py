"""`memoryview`: parts of bytes without copies, writing through them, and numbers of several sizes."""

import sys

n = len(sys.argv)
data = b"hello world" * n
buffer = bytearray(data)


class Reader:
    """Takes one part after the other."""

    def __init__(self, data: bytes) -> None:
        self.view = memoryview(data)
        self.at = 0

    def take(self, count: int) -> memoryview:
        part = self.view[self.at : self.at + count]
        self.at += count
        return part

    def number(self) -> int:
        return int.from_bytes(bytes(self.take(2)), "big")


def fill(view: memoryview, by: int) -> None:
    for place in range(len(view)):
        view[place] = view[place] ^ by


def swap(view: memoryview) -> None:
    view[0], view[-1] = view[-1], view[0]
    view[1:3] = view[2:4]
    view[1] += 1


view = memoryview(data)
print(view[1], view[-1], len(view), view[1:4].tobytes(), bytes(view[2:]), bytearray(view[1:3]), view.tolist()[:3])
print(view.readonly, view.nbytes, view.itemsize, view.format, view.ndim, view.shape, view.strides, view.suboffsets)
print(view.obj, view.contiguous, view.c_contiguous, view.f_contiguous, view.hex(), view.hex(":", 2))
part = view[::3]
print(part.tobytes(), part.strides, part.shape, part.contiguous, part.nbytes, part[::-1].tolist(), part[1:][0])
print(view[4:1].tobytes(), view[4:1:-1].tobytes(), view[10 * n + 5 :].shape, view[-3:-1].tobytes(), view[1:][1:].tobytes())
print(view == data, view[1:3] == b"el", b"he" == view[:2], view == buffer, view != b"a", view[:2] == memoryview(b"he"))
print(part == b"hlwl", view[1:] == view, view.count(108), view.index(108), view.index(108, 4), 104 in view, 0 in view)
print([byte for byte in view[:3]], sum(view), max(view), sorted(view[:3]), list(view[:2]), tuple(view[:2]))
print(hash(view) == hash(data), {view: 1}[memoryview(data)], bool(view), bool(view[:0]), [*reversed(view[:3])])
print([bytes(view[i : i + 4]) for i in range(0, len(view), 4)], isinstance(view, memoryview), type(view).__name__)

# Writing goes through to the array.
view = memoryview(buffer)
view[0] = 72
view[-1:] = b"!"
view[1:3] = bytearray(b"EL")
view[::5] = memoryview(b"xyz")
inner = view[3:5]
inner[0] = 76
buffer[4] = 79
buffer[5:7] = b"--"
print(buffer, inner[1], bytes(view), view.readonly, view.toreadonly().readonly)
fill(view[1:3], 3)
swap(view)
print(buffer)

# Once all views are released, the array can grow again.
view.release()
print(inner[0], inner.tobytes())
inner.release()
inner.release()
buffer.append(33)
with memoryview(buffer) as view:
    first = bytes(view[1:][1:3])
del buffer[:3]
buffer += bytes(memoryview(buffer)[:2])
print(buffer, first)
try:
    print(view[0])
except ValueError as error:
    print(error)
print(view == view, view == buffer)

reader = Reader(b"\x01\x02abc\x00\x09")
print(reader.number(), reader.take(3).tobytes(), reader.number(), len(reader.take(5)))

# Numbers that are larger than one byte.
numbers = bytes(range(100, 116)) + bytes(range(240, 256))
for format in ["B", "b", "H", "h", "I", "i", "@Q", "q", "L", "l", "N", "n"]:
    view = memoryview(numbers).cast(format)
    print(format, view.tolist(), len(view), view.itemsize, view.nbytes, view.shape, view.strides, view.format)
    print(view[1:].tobytes(), view[::-2].tolist(), view[0] == view.cast("B")[0])
buffer = bytearray(16)
view = memoryview(buffer).cast("i")
view[1] = -5
view[2:3] = memoryview(bytes([1, 2, 3, 4])).cast("i")
print(buffer, view.tolist(), view.cast("B")[4], view == memoryview(buffer), view.cast("b") == memoryview(buffer))

for change in range(8):
    view = memoryview(buffer).cast("h" if change < 6 else "B")
    try:
        if change == 0:
            view[0] = 40_000 * n
        elif change == 1:
            print(view[8 * n])
        elif change == 2:
            view[0:2] = b"abcd"
        elif change == 3:
            print(view.cast("i")[0])
        elif change == 4:
            print(view[::2].cast("B")[0])
        elif change == 5:
            print(view.toreadonly()[0], hash(view))
        elif change == 6:
            print(view.cast("x")[0])
        else:
            print(view[1:].cast("I")[0])
    except (ValueError, TypeError, IndexError) as error:
        print(type(error).__name__, error)
