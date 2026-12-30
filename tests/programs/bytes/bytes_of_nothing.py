"""Displays without items as bytes: nothing else says that these would be numbers."""


class Packer:
    def bytes(self, x: int) -> int:
        return x + 1

    def pack(self) -> bytes:
        return bytes([self.bytes(1)])


print(bytes([]), bytearray([]), bytes(()), bytearray(()))
print(bytes([] + []), b"a".join([]), bytes([x for x in []]))
print(Packer().pack())
