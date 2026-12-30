"""Objects that show their bytes."""
import sys


class Block:
    def __init__(self, size: int) -> None:
        self.data = bytearray(range(size))
        self.asked = 0

    def __buffer__(self, flags: int, /) -> memoryview:
        self.asked += 1
        print("asked", flags)
        return memoryview(self.data)[1:]


class Both:
    def __bytes__(self) -> bytes:
        return b"from bytes"

    def __buffer__(self, flags: int) -> memoryview:
        return memoryview(b"from buffer")


b = Block(len(sys.argv) + 4)
m = memoryview(b)
print(m[0], len(m), m.readonly, m.tolist())
m[0] = 200
print(b.data, bytes(b), bytearray(b), b.asked)
m.release()
print(bytes(b))
print(bytes(Both()), bytearray(Both()), bytes(memoryview(Both())))
print(sum(memoryview(Block(4))), bytes(b.__buffer__(0)))
